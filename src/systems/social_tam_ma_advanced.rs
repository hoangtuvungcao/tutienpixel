//! Public advanced commands and packet fields, with private server decisions
//! kept explicit as local match policy. No account state is used or rewarded.
use super::*;

pub(super) struct Ferry {
    phase: &'static str,
    dock: &'static str,
    from: f64,
    to: f64,
    start: i64,
    until: i64,
    remaining: i64,
}

impl Ferry {
    pub(super) fn new(now: i64) -> Self {
        Self {
            phase: "do",
            dock: "A",
            from: 0.0,
            to: 1.0,
            start: now,
            until: now + 6_000,
            remaining: 0,
        }
    }

    pub(super) fn view(&self) -> Value {
        json!({"pha":self.phase,"ben":self.dock,"tu":self.from,"den":self.to,"bat":self.start,"het":self.until})
    }

    fn progress(&self, now: i64) -> f64 {
        if self.phase != "di" {
            return self.from;
        }
        let t =
            ((now - self.start) as f64 / (self.until - self.start).max(1) as f64).clamp(0.0, 1.0);
        self.from + (self.to - self.from) * t
    }

    fn advance(&mut self, now: i64) {
        // Bounded catch-up: an idle server cannot iterate unbounded crossings.
        for _ in 0..128 {
            if now < self.until {
                return;
            }
            let at = self.until;
            match self.phase {
                "do" => {
                    self.phase = "di";
                    self.start = at;
                    self.until = at + 14_000;
                }
                "ket" => {
                    self.phase = "di";
                    self.start = at;
                    self.until = at + self.remaining.max(1);
                }
                _ => {
                    self.phase = "do";
                    self.from = self.to;
                    self.to = 1.0 - self.from;
                    self.dock = if self.from == 0.0 { "A" } else { "B" };
                    self.start = at;
                    self.until = at + 6_000;
                }
            }
        }
        if now >= self.until {
            *self = Self::new(now);
        }
    }

    pub(super) fn pause(&mut self, now: i64) -> bool {
        if self.phase != "di" {
            return false;
        }
        self.from = self.progress(now);
        self.remaining = (self.until - now).max(1);
        self.phase = "ket";
        self.start = now;
        self.until = now + 15_000;
        true
    }
}

fn ferry_point(state: &AppState, progress: f64) -> Option<(f64, f64)> {
    let route = map_def(state, MAP)?["tm"]["do"]["duong"].as_array()?;
    let points: Option<Vec<_>> = route
        .iter()
        .map(|p| p["x"].as_f64().zip(p["y"].as_f64()))
        .collect();
    let points = points?;
    if points.len() < 2 {
        return None;
    }
    let length: f64 = points
        .windows(2)
        .map(|p| (p[1].0 - p[0].0).hypot(p[1].1 - p[0].1))
        .sum();
    let mut left = progress.clamp(0.0, 1.0) * length;
    for p in points.windows(2) {
        let distance = (p[1].0 - p[0].0).hypot(p[1].1 - p[0].1);
        if left <= distance {
            let t = if distance == 0.0 {
                0.0
            } else {
                left / distance
            };
            return Some((
                p[0].0 + (p[1].0 - p[0].0) * t,
                p[0].1 + (p[1].1 - p[0].1) * t,
            ));
        }
        left -= distance;
    }
    points.last().copied()
}

pub(super) struct Hound {
    x: f64,
    y: f64,
    dir: u8,
    state: &'static str,
    until: i64,
    tick: i64,
    bark: i64,
    target: Option<String>,
    patrol: usize,
    goal: Option<(usize, usize)>,
    cut: Option<usize>,
    path: VecDeque<(f64, f64)>,
}

impl Hound {
    fn new(point: (f64, f64), now: i64) -> Self {
        Self {
            x: point.0,
            y: point.1,
            dir: 0,
            state: "di",
            until: 0,
            tick: now,
            bark: 0,
            target: None,
            patrol: 0,
            goal: None,
            cut: None,
            path: VecDeque::new(),
        }
    }

    pub(super) fn packet(&self, now: i64) -> Value {
        let mut out = packet("khuyen", now);
        out["x"] = json!(self.x);
        out["y"] = json!(self.y);
        out["dir"] = json!(self.dir);
        out["tt"] = json!(self.state);
        out
    }
}

/// Small four-neighbour BFS over public ground, with bridge cuts applied. No
/// diagonal shortcuts or client coordinates can route the hound over the void.
fn land_path(
    state: &AppState,
    cut: Option<usize>,
    start: (f64, f64),
    end: (f64, f64),
) -> VecDeque<(f64, f64)> {
    let Some(map) = map_def(state, MAP) else {
        return VecDeque::new();
    };
    let Some(w) = map["width"]
        .as_u64()
        .and_then(|n| usize::try_from(n).ok())
        .filter(|n| *n > 0 && *n <= 128)
    else {
        return VecDeque::new();
    };
    let Some(h) = map["height"]
        .as_u64()
        .and_then(|n| usize::try_from(n).ok())
        .filter(|n| *n > 0 && *n <= 128)
    else {
        return VecDeque::new();
    };
    let blocked: HashSet<_> = cut
        .and_then(|i| map["tm"]["cau"][i]["cat"].as_array())
        .into_iter()
        .flatten()
        .filter_map(Value::as_u64)
        .map(|n| n as usize)
        .collect();
    let walkable = |index: usize| {
        if blocked.contains(&index) {
            return false;
        }
        let row = &map["ground"][index / w];
        let key = row
            .as_str()
            .and_then(|row| row.chars().nth(index % w))
            .map(|c| c.to_string())
            .or_else(|| row[index % w].as_str().map(str::to_owned));
        key.is_some_and(|key| map["legend"][&key]["block"] == false)
    };
    let cell = |p: (f64, f64)| -> Option<usize> {
        if !p.0.is_finite() || !p.1.is_finite() || p.0 < 0.0 || p.1 < 0.0 {
            return None;
        }
        let (x, y) = ((p.0 / 32.0).floor() as usize, (p.1 / 32.0).floor() as usize);
        (x < w && y < h).then_some(y * w + x)
    };
    let (Some(start), Some(end)) = (cell(start), cell(end)) else {
        return VecDeque::new();
    };
    if !walkable(start) || !walkable(end) {
        return VecDeque::new();
    }
    let mut previous = vec![usize::MAX; w * h];
    previous[start] = start;
    let mut queue = VecDeque::from([start]);
    while let Some(index) = queue.pop_front() {
        if index == end {
            break;
        }
        let (x, y) = (index % w, index / w);
        for (nx, ny) in [
            (x.wrapping_sub(1), y),
            (x + 1, y),
            (x, y.wrapping_sub(1)),
            (x, y + 1),
        ] {
            if nx >= w || ny >= h {
                continue;
            }
            let next = ny * w + nx;
            if previous[next] == usize::MAX && walkable(next) {
                previous[next] = index;
                queue.push_back(next);
            }
        }
    }
    if previous[end] == usize::MAX {
        return VecDeque::new();
    }
    let mut route = VecDeque::new();
    let mut index = end;
    while index != start {
        route.push_front((
            (index % w) as f64 * 32.0 + 16.0,
            (index / w) as f64 * 32.0 + 16.0,
        ));
        index = previous[index];
    }
    route
}

impl Game {
    pub(super) fn settle_passengers(&mut self, state: &AppState) {
        if ["dem", "hop", "lo_vai"].contains(&self.phase) {
            return;
        }
        let Some(ferry) = self.ferry.as_ref() else {
            return;
        };
        let dock = if ferry.from < 0.5 { "benA" } else { "benB" };
        let Some(point) = map_def(state, MAP).and_then(|map| {
            map["tm"]["do"][dock]["x"]
                .as_f64()
                .zip(map["tm"]["do"][dock]["y"].as_f64())
        }) else {
            return;
        };
        for p in self.members.iter_mut().filter(|p| p.boat_seat.is_some()) {
            p.boat_seat = None;
            p.x = point.0;
            p.y = point.1;
            p.position_dirty = true;
            let mut out = packet("dat", AppState::now_ms());
            out["x"] = json!(point.0);
            out["y"] = json!(point.1);
            out["xuong"] = json!(true);
            let _ = p.tx.send(out.to_string());
        }
    }

    pub(super) fn advance_advanced(&mut self, state: &AppState, now: i64) {
        if self.advanced && ["dem", "hop"].contains(&self.phase) {
            if let Some(ferry) = self.ferry.as_mut() {
                ferry.advance(now);
                if let Some((x, y)) = ferry_point(state, ferry.progress(now)) {
                    for p in self
                        .members
                        .iter_mut()
                        .filter(|p| !p.left && p.boat_seat.is_some())
                    {
                        let seat = p.boat_seat.unwrap();
                        p.x = x + 14.0 * ((seat % 3) as f64 - 1.0);
                        p.y = y + 10.0 * (seat / 3) as f64 - 6.0;
                        p.position_dirty = true;
                    }
                    let dock = if ferry.dock == "A" { "benA" } else { "benB" };
                    let landing = map_def(state, MAP).and_then(|map| {
                        map["tm"]["do"][dock]["x"]
                            .as_f64()
                            .zip(map["tm"]["do"][dock]["y"].as_f64())
                    });
                    let mut updates = Vec::new();
                    for corpse in self.corpses.iter_mut().filter(|c| c["thuyen"] == true) {
                        if ferry.phase == "do" {
                            if let Some((x, y)) = landing {
                                corpse["x"] = json!(x);
                                corpse["y"] = json!(y);
                                corpse["thuyen"] = json!(false);
                            }
                        } else {
                            let seat = corpse["thuyenSo"].as_u64().unwrap_or(0) as usize;
                            corpse["x"] = json!(x + 14.0 * ((seat % 3) as f64 - 1.0));
                            corpse["y"] = json!(y + 10.0 * (seat / 3) as f64 - 6.0);
                        }
                        updates.push(corpse.clone());
                    }
                    for corpse in updates {
                        self.broadcast(&corpse);
                    }
                }
            }
        }
        self.advance_hound(state, now);
        let mirror = map_def(state, MAP).and_then(|m| {
            m["tm"]["kinh"]["soi"]["x"]
                .as_f64()
                .zip(m["tm"]["kinh"]["soi"]["y"].as_f64())
        });
        for i in 0..self.members.len() {
            let p = &self.members[i];
            // The private server's visibility book is unavailable. Local
            // policy records living masks observed within public Ma sight.
            let observed: Vec<_> = if self.phase == "dem" && p.alive && p.in_room {
                self.members
                    .iter()
                    .filter(|other| {
                        other.alive
                            && !other.left
                            && other.in_room
                            && near(p, (other.x, other.y), if p.ma { 224.0 } else { 176.0 })
                    })
                    .map(|other| other.disguise.as_ref().map_or(other.mask, |d| d.mask))
                    .collect()
            } else {
                Vec::new()
            };
            self.members[i].observed.extend(observed);
            let p = &mut self.members[i];
            if p.disguise.as_ref().is_some_and(|d| now >= d.until) {
                self.break_disguise(i, now);
            }
            let p = &mut self.members[i];
            if p.mirror
                && (self.phase != "dem"
                    || !self.advanced
                    || p.left
                    || mirror.is_none_or(|point| !near(p, point, MIRROR_RANGE)))
            {
                p.mirror = false;
                let mut packet = packet("kinh", now);
                packet["tat"] = json!(true);
                self.send(&self.members[i].id, &packet);
            }
        }
    }

    fn advance_hound(&mut self, state: &AppState, now: i64) {
        if !self.advanced || !self.hound_enabled || !["dem", "hop"].contains(&self.phase) {
            return;
        }
        let Some(spawn) = map_point(state, "chuong") else {
            return;
        };
        let mut dog = self.hound.take().unwrap_or_else(|| Hound::new(spawn, now));
        let dt = (now - dog.tick).clamp(0, 500) as f64 / 1000.0;
        dog.tick = now;
        if self.phase != "dem" {
            self.hound = Some(dog);
            return;
        }
        let eligible =
            |p: &&Member| p.ma && p.alive && !p.left && p.in_room && p.boat_seat.is_none();
        if dog.state == "duoi"
            && (now >= dog.until
                || !self
                    .members
                    .iter()
                    .filter(eligible)
                    .any(|p| dog.target.as_ref() == Some(&p.id)))
        {
            dog.state = "ngu";
            dog.until = now + 2_000;
            dog.target = None;
            dog.path.clear();
            dog.goal = None;
        }
        if ["an", "ngu"].contains(&dog.state) && now >= dog.until {
            dog.state = "di";
        }
        if dog.state == "di" {
            if let Some(p) = self
                .members
                .iter()
                .filter(eligible)
                .filter(|p| (p.x - dog.x).hypot(p.y - dog.y) <= 128.0)
                .min_by(|a, b| {
                    (a.x - dog.x)
                        .hypot(a.y - dog.y)
                        .total_cmp(&(b.x - dog.x).hypot(b.y - dog.y))
                })
            {
                dog.state = "duoi";
                dog.until = now + 6_000;
                dog.target = Some(p.id.clone());
                dog.goal = None;
                self.log(json!({"loai":"khuyen","ke":p.mask}), now);
            }
        }
        if !["an", "ngu"].contains(&dog.state) {
            let cut = self.sabotage.as_ref().and_then(|s| s.bridge);
            if cut != dog.cut {
                dog.cut = cut;
                dog.goal = None;
                dog.path.clear();
            }
            let patrol = [
                "chuong",
                "hon_dang",
                "chep_kinh",
                "luyen_dan",
                "quet_tuyet",
                "lau_kinh",
                "tuoi_thao",
                "tran_nhan_tay",
            ];
            let target = dog
                .target
                .as_ref()
                .and_then(|id| self.members.iter().find(|p| &p.id == id))
                .map(|p| (p.x, p.y))
                .or_else(|| map_point(state, patrol[dog.patrol % patrol.len()]));
            if let Some(target) = target {
                let goal = (
                    (target.0 / 32.0).floor() as usize,
                    (target.1 / 32.0).floor() as usize,
                );
                if dog.goal != Some(goal) || dog.path.is_empty() {
                    dog.path = land_path(state, cut, (dog.x, dog.y), target);
                    dog.goal = Some(goal);
                    if dog.path.is_empty() && dog.state == "di" {
                        dog.patrol = (dog.patrol + 1) % patrol.len();
                    }
                }
                let mut budget = 68.0 * 0.8 * dt;
                while budget > 0.0 {
                    let Some(&(x, y)) = dog.path.front() else {
                        break;
                    };
                    let (dx, dy) = (x - dog.x, y - dog.y);
                    let distance = dx.hypot(dy);
                    if distance > 0.0 {
                        dog.dir = if dx.abs() > dy.abs() {
                            if dx > 0.0 {
                                2
                            } else {
                                1
                            }
                        } else if dy > 0.0 {
                            0
                        } else {
                            3
                        };
                    }
                    if distance <= budget {
                        dog.x = x;
                        dog.y = y;
                        dog.path.pop_front();
                        budget -= distance;
                    } else {
                        dog.x += dx / distance * budget;
                        dog.y += dy / distance * budget;
                        budget = 0.0;
                    }
                }
                if dog.path.is_empty() && dog.state == "di" {
                    dog.patrol = (dog.patrol + 1) % patrol.len();
                    dog.goal = None;
                }
            }
        }
        if dog.state == "duoi" && now - dog.bark >= 700 {
            dog.bark = now;
            let mut bark = packet("sua", now);
            bark["x"] = json!(dog.x);
            bark["y"] = json!(dog.y);
            for p in self
                .members
                .iter()
                .filter(|p| !p.left && near(p, (dog.x, dog.y), 320.0))
            {
                self.send(&p.id, &bark);
            }
        }
        self.hound = Some(dog);
    }

    pub(super) fn break_disguise(&mut self, i: usize, now: i64) {
        let p = &mut self.members[i];
        if p.disguise.take().is_some() {
            let mut effect = packet("khoiMa", now);
            effect["x"] = json!(p.x);
            effect["y"] = json!(p.y);
            self.broadcast(&effect);
        }
    }

    pub(super) fn advanced_action(
        &mut self,
        state: &AppState,
        i: usize,
        cmd: &str,
        args: &Value,
        now: i64,
    ) -> Value {
        if !self.advanced {
            return deny("nang_cao", "Hãy bật luật nâng cao trong phòng chờ.");
        }
        if self.members[i].boat_seat.is_some() && !["tamma.thuyen", "tamma.chieuHon"].contains(&cmd)
        {
            return deny("tren_thuyen", "Đang trên Linh Thuyền.");
        }
        match cmd {
            "tamma.thuyen" => {
                let Some(ferry) = self.ferry.as_ref() else {
                    return deny("sai_luc", "Không tìm thấy Linh Thuyền.");
                };
                if ferry.phase != "do" {
                    return deny("thuyen_di", "Đò đã rời bến.");
                }
                let dock = if ferry.dock == "A" { "benA" } else { "benB" };
                let Some(point) = map_def(state, MAP).and_then(|map| {
                    map["tm"]["do"][dock]["x"]
                        .as_f64()
                        .zip(map["tm"]["do"][dock]["y"].as_f64())
                }) else {
                    return deny("sai_luc", "Bến đò chưa sẵn sàng.");
                };
                if self.members[i].boat_seat.is_some() {
                    let p = &mut self.members[i];
                    p.boat_seat = None;
                    p.boat_after = now + 20_000;
                    p.x = point.0;
                    p.y = point.1;
                    p.position_dirty = true;
                    let mut out = packet("dat", now);
                    out["x"] = json!(point.0);
                    out["y"] = json!(point.1);
                    out["xuong"] = json!(true);
                    self.send(&self.members[i].id, &out);
                    return json!({"ok":true,"len":false});
                }
                if now < self.members[i].boat_after {
                    return deny("cho_chuyen", "Chờ một chuyến nữa mới lên lại được.");
                }
                if !near(&self.members[i], point, 56.0) {
                    return deny("xa", "Hãy tới gần bến đò.");
                }
                let used: HashSet<_> = self.members.iter().filter_map(|p| p.boat_seat).collect();
                let Some(seat) = (0..MAX).find(|seat| !used.contains(seat)) else {
                    return deny("het_cho", "Đò đã đủ chỗ.");
                };
                self.members[i].boat_seat = Some(seat);
                self.members[i].hold = None;
                self.members[i].mirror = false;
                self.members[i]
                    .tasks
                    .iter_mut()
                    .for_each(|t| t.opened = None);
                self.advance_advanced(state, now);
                json!({"ok":true,"len":true})
            }
            "tamma.banhBao" => {
                if !self.members[i].alive {
                    return deny("da_chet", "Du Hồn không thể cho ăn.");
                }
                if !self.members[i].ma {
                    return deny("khong_phai_ma", "Chỉ Tâm Ma mang bánh bao.");
                }
                if self.members[i].food_used {
                    return deny("da_dung", "Mỗi ván chỉ có một bánh bao.");
                }
                if self.members[i].boat_seat.is_some() {
                    return deny("tren_thuyen", "Đang trên Linh Thuyền.");
                }
                let Some(dog) = self.hound.as_ref() else {
                    return deny("sai_luc", "Linh Khuyển chưa tới.");
                };
                if dog.state == "an" {
                    return deny("dang_hoi", "Linh Khuyển đang ăn.");
                }
                if !near(&self.members[i], (dog.x, dog.y), 160.0) {
                    return deny("xa", "Hãy đứng gần Linh Khuyển.");
                }
                self.members[i].food_used = true;
                let dog = self.hound.as_mut().unwrap();
                dog.state = "an";
                dog.until = now + 30_000;
                dog.target = None;
                dog.path.clear();
                dog.goal = None;
                json!({"ok":true})
            }
            "tamma.huyen" => {
                let p = &self.members[i];
                if !p.alive {
                    return deny("da_chet", "Du Hồn không thể Huyễn Hình.");
                }
                if !p.ma {
                    return deny("khong_phai_ma", "Chỉ Tâm Ma được Huyễn Hình.");
                }
                if p.ma_khi < DISGUISE_TASKS {
                    return deny("chua_mo_khoa", "Chưa đủ Ma Khí.");
                }
                if p.disguise.is_some() || now < p.disguise_at {
                    return deny("dang_hoi", "Huyễn Hình đang hồi.");
                }
                let Some(mask) = args["mat"].as_u64().and_then(|n| usize::try_from(n).ok()) else {
                    return deny("khong_muc_tieu", "Mặt nạ không hợp lệ.");
                };
                if mask == p.mask
                    || !p.observed.contains(&mask)
                    || !self
                        .members
                        .iter()
                        .any(|m| m.mask == mask && m.alive && !m.left && m.in_room)
                {
                    return deny("khong_muc_tieu", "Chỉ đội lốt người còn sống đã nhìn thấy.");
                }
                self.members[i].disguise = Some(Disguise {
                    mask,
                    until: now + DISGUISE_MS,
                });
                self.members[i].disguise_at = now + DISGUISE_COOLDOWN_MS;
                let mut effect = packet("khoiMa", now);
                effect["x"] = json!(self.members[i].x);
                effect["y"] = json!(self.members[i].y);
                self.broadcast(&effect);
                self.log(
                    json!({"loai":"huyen","ke":self.members[i].mask,"mat":mask}),
                    now,
                );
                json!({"ok":true})
            }
            "tamma.soi" => {
                if args["bat"] == false {
                    self.members[i].mirror = false;
                    let mut out = packet("kinh", now);
                    out["tat"] = json!(true);
                    self.send(&self.members[i].id, &out);
                    return json!({"ok":true});
                }
                if args["bat"] != true {
                    return deny("sai_luc", "Thao tác soi không hợp lệ.");
                }
                if self.sabotage.as_ref().is_some_and(|s| s.kind == "duc_kinh") {
                    return deny("duc", "Mặt nước đục, không soi được.");
                }
                let Some(def) = map_def(state, MAP) else {
                    return deny("sai_luc", "Không tìm thấy Thủy Kính.");
                };
                let point = def["tm"]["kinh"]["soi"]["x"]
                    .as_f64()
                    .zip(def["tm"]["kinh"]["soi"]["y"].as_f64());
                if point.is_none_or(|point| !near(&self.members[i], point, MIRROR_RANGE)) {
                    return deny("xa", "Hãy tới gần Thủy Kính.");
                }
                self.members[i].mirror = true;
                json!({"ok":true,"vung":def["tm"]["kinh"]["vung"]})
            }
            "tamma.chieuHon" => {
                if self.members[i].alive {
                    return deny("sai_luc", "Chỉ Du Hồn được Chiêu Hồn.");
                }
                if self.members[i].summon_used {
                    return deny("da_dung", "Mỗi ván chỉ Chiêu Hồn một lần.");
                }
                self.members[i].summon_used = true;
                let p = &self.members[i];
                let mut effect = packet("chieu", now);
                effect["x"] = json!(p.x);
                effect["y"] = json!(p.y);
                for recipient in self
                    .members
                    .iter()
                    .filter(|m| !m.left && near(m, (p.x, p.y), 192.0))
                {
                    self.send(&recipient.id, &effect);
                }
                json!({"ok":true})
            }
            _ => deny("nang_cao", "Thao tác nâng cao chưa được hỗ trợ."),
        }
    }

    pub(super) fn mirror_packet(&self, state: &AppState, now: i64) -> Option<Value> {
        if self.phase != "dem" || !self.advanced {
            return None;
        }
        let regions = map_def(state, MAP)?["tm"]["kinh"]["vung"].as_array()?;
        let cloudy = self.sabotage.as_ref().is_some_and(|s| s.kind == "duc_kinh");
        let mut dots = serde_json::Map::new();
        for region in regions {
            let (Some(id), Some(x), Some(y), Some(radius)) = (
                region["id"].as_str(),
                region["x"].as_f64(),
                region["y"].as_f64(),
                region["r"].as_f64(),
            ) else {
                continue;
            };
            let seen = if cloudy {
                Vec::new()
            } else {
                self.members
                    .iter()
                    .filter(|p| {
                        p.alive && !p.left && p.in_room && (p.x - x).hypot(p.y - y) <= radius
                    })
                    .map(|p| json!([p.x, p.y, p.disguise.as_ref().map_or(p.mask, |d| d.mask)]))
                    .collect()
            };
            dots.insert(id.into(), json!(seen));
        }
        let mut out = packet("kinh", now);
        out["duc"] = json!(cloudy);
        out["vung"] = Value::Object(dots);
        if !cloudy {
            if let Some(dog) = &self.hound {
                if let Some(region) = regions.iter().find(|r| {
                    r["x"]
                        .as_f64()
                        .zip(r["y"].as_f64())
                        .zip(r["r"].as_f64())
                        .is_some_and(|((x, y), radius)| (dog.x - x).hypot(dog.y - y) <= radius)
                }) {
                    out["khuyen"] = json!([dog.x, dog.y, region["id"]]);
                }
            }
        }
        Some(out)
    }
}

/// Keep authoritative account identity/appearance intact. Ordinary world
/// serializers apply only this runtime visual override to a copied snapshot.
pub(in super::super) fn world_player(room: &MapRoom, p: &OnlinePlayer) -> Value {
    let mut out = p.to_snap_json();
    if room.map_id == MAP {
        if let Some(disguise) = room
            .social_runtime
            .get("tamma")
            .and_then(|v| v["disguises"].get(&p.id))
            .filter(|v| v.is_object())
        {
            out["name"] = disguise["name"].clone();
            out["cfg"] = disguise["cfg"].clone();
        }
    }
    out
}

/// Runtime `cutTiles` contains the map's public flattened tile indices. Return
/// sanitized coordinates for the existing movement router's blocked overlay;
/// this preserves its swept footbox, bent paths and speed-credit validation.
pub(in super::super) fn cut_tiles(room: &MapRoom, id: &str) -> Vec<(usize, usize)> {
    if room.map_id != MAP || !room.players.contains_key(id) {
        return Vec::new();
    }
    let Some(runtime) = room
        .social_runtime
        .get("tamma")
        .filter(|v| v["phase"] == "dem")
    else {
        return Vec::new();
    };
    let Some(width) = runtime["mapWidth"].as_u64().filter(|w| *w > 0 && *w <= 512) else {
        return Vec::new();
    };
    let Some(height) = runtime["mapHeight"]
        .as_u64()
        .filter(|h| *h > 0 && *h <= 512)
    else {
        return Vec::new();
    };
    let Some(tiles) = runtime["cutTiles"].as_array() else {
        return Vec::new();
    };
    let mut cells: Vec<_> = tiles
        .iter()
        .filter_map(Value::as_u64)
        .filter(|tile| *tile < width * height)
        .map(|tile| ((tile % width) as usize, (tile / width) as usize))
        .collect();
    cells.sort_unstable();
    cells.dedup();
    cells
}

/// A ferry passenger's coordinates belong to the activity simulation until
/// disembarkation; normal movement cannot buy additional speed or leave it.
pub(in super::super) fn transport_locked(room: &MapRoom, id: &str) -> bool {
    room.map_id == MAP
        && room.players.contains_key(id)
        && room
            .social_runtime
            .get("tamma")
            .and_then(|v| v["passengers"].as_array())
            .is_some_and(|ids| ids.iter().any(|value| value.as_str() == Some(id)))
}
