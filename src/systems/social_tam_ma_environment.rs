//! Public environmental wire contracts. Schedules, eligibility and secrecy
//! decisions that the recovered client cannot supply are explicit local rules.
use super::*;

const BLOOD_FIRST: i64 = 150_000;
const BLOOD_EVERY: i64 = 180_000;
const BLOOD_MS: i64 = 30_000;
const BLOOD_WARNING: i64 = 5_000;
const EYES_EVERY: i64 = 4_000;
const EYES_RANGE: f64 = 96.0;
const TIDE_FIRST: i64 = 75_000;
const TIDE_EVERY: i64 = 150_000;
const TIDE_MS: i64 = 40_000;
const TIDE_NEAR: f64 = 64.0;
const SNOW_MS: i64 = 12_000;
const SNOW_STRIDE: f64 = 12.0;
const MAX_PRINTS: usize = MAX * 40;
const CHIME_RANGE: f64 = 384.0;
const CHIME_MS: i64 = 1_500;

#[derive(Default)]
pub(super) struct Environment {
    tracks: HashMap<String, Track>,
    prints: VecDeque<Footprint>,
    chimes: HashMap<usize, i64>,
    eyes: Option<i64>,
}

struct Track {
    x: f64,
    y: f64,
    at: i64,
    stride: f64,
}

struct Footprint {
    x: f64,
    y: f64,
    mask: usize,
    at: i64,
}

fn window(started: i64, now: i64, first: i64, every: i64, duration: i64) -> Option<(i64, i64)> {
    let elapsed = now.checked_sub(started)?;
    if elapsed < first {
        return None;
    }
    let cycle = (elapsed - first) / every;
    let begin = started
        .checked_add(first)?
        .checked_add(cycle.checked_mul(every)?)?;
    let end = begin.checked_add(duration)?;
    (now < end).then_some((begin, end))
}

fn cell(map: &Value, x: f64, y: f64) -> Option<usize> {
    let w = map["width"].as_u64().filter(|w| *w > 0 && *w <= 512)? as usize;
    let h = map["height"].as_u64().filter(|h| *h > 0 && *h <= 512)? as usize;
    if !x.is_finite() || !y.is_finite() || x < 0.0 || y < 0.0 {
        return None;
    }
    let (x, y) = ((x / 32.0).floor() as usize, (y / 32.0).floor() as usize);
    (x < w && y < h).then_some(y * w + x)
}

fn ground(map: &Value, index: usize) -> bool {
    let Some(w) = map["width"].as_u64().filter(|w| *w > 0) else {
        return false;
    };
    let w = w as usize;
    let row = &map["ground"][index / w];
    let key = row
        .as_str()
        .and_then(|row| row.chars().nth(index % w))
        .map(|c| c.to_string())
        .or_else(|| row[index % w].as_str().map(str::to_owned));
    key.is_some_and(|key| map["legend"][&key]["block"] == false)
}

/// Public typed arrays are captured as numeric-key JSON objects in SQL. Both
/// that immutable seed shape and ordinary JSON arrays name the same tile.
pub(super) fn tile_metadata(map: &Value, key: &str, index: usize) -> Option<u64> {
    let values = &map["tm"][key];
    values
        .get(index)
        .or_else(|| values.get(index.to_string().as_str()))
        .and_then(Value::as_u64)
}

fn bush(map: &Value, index: usize) -> u64 {
    tile_metadata(map, "bui", index).unwrap_or(0)
}

/// Public tile sight/bush metadata is reused, rather than trusting a client's
/// hidden flag. Rim-cloud concealment is an explicit local use of GAN=64.
fn sight(
    state: &AppState,
    from: (f64, f64),
    to: (f64, f64),
    ma: bool,
    fog: bool,
    moon: bool,
    tide: bool,
) -> bool {
    let Some(map) = map_def(state, MAP) else {
        return false;
    };
    let (Some(origin), Some(target)) = (cell(map, from.0, from.1), cell(map, to.0, to.1)) else {
        return false;
    };
    let distance = (from.0 - to.0).hypot(from.1 - to.1);
    let range = (if ma { 224.0 } else { 176.0 })
        * (if fog && !ma { 0.38 } else { 1.0 })
        * (if moon { 0.72 } else { 1.0 });
    if distance > range {
        return false;
    }
    if tide && tile_metadata(map, "vien", target) == Some(1) && distance > TIDE_NEAR {
        return false;
    }
    let own_bush = bush(map, origin);
    if bush(map, target) != 0 && bush(map, target) != own_bush && distance > 40.0 {
        return false;
    }
    // Supercover grid traversal checks every crossed tile, including both
    // neighbours at an exact corner. No sub-tile gap can reveal through walls.
    let width = map["width"].as_u64().unwrap() as i64;
    let height = map["height"].as_u64().unwrap() as i64;
    let (mut x, mut y) = (origin as i64 % width, origin as i64 / width);
    let (end_x, end_y) = (target as i64 % width, target as i64 / width);
    let (dx, dy) = (to.0 - from.0, to.1 - from.1);
    let (step_x, step_y) = (dx.signum() as i64, dy.signum() as i64);
    let mut tx = if dx == 0.0 {
        f64::INFINITY
    } else {
        ((x + i64::from(dx > 0.0)) as f64 * 32.0 - from.0) / dx
    };
    let mut ty = if dy == 0.0 {
        f64::INFINITY
    } else {
        ((y + i64::from(dy > 0.0)) as f64 * 32.0 - from.1) / dy
    };
    let delta_x = if dx == 0.0 {
        f64::INFINITY
    } else {
        32.0 / dx.abs()
    };
    let delta_y = if dy == 0.0 {
        f64::INFINITY
    } else {
        32.0 / dy.abs()
    };
    let clear = |x: i64, y: i64, t: f64| {
        if x < 0 || y < 0 || x >= width || y >= height {
            return false;
        }
        let index = (y * width + x) as usize;
        tile_metadata(map, "nhin", index).is_some_and(|value| value != 1)
            && (bush(map, index) == 0 || bush(map, index) == own_bush || distance * t <= 40.0)
    };
    for _ in 0..1_024 {
        if (x, y) == (end_x, end_y) {
            return true;
        }
        let t = tx.min(ty).clamp(0.0, 1.0);
        if (tx - ty).abs() < 1e-10 {
            if !clear(x + step_x, y, t) || !clear(x, y + step_y, t) {
                return false;
            }
            x += step_x;
            y += step_y;
            tx += delta_x;
            ty += delta_y;
        } else if tx < ty {
            x += step_x;
            tx += delta_x;
        } else {
            y += step_y;
            ty += delta_y;
        }
        if !clear(x, y, t) {
            return false;
        }
    }
    // Malformed geometry never grants a visibility exception.
    false
}

impl Game {
    pub(super) fn blood_moon_active(&self, now: i64) -> bool {
        self.advanced
            && self.phase == "dem"
            && window(self.started, now, BLOOD_FIRST, BLOOD_EVERY, BLOOD_MS).is_some()
    }

    pub(super) fn kill_cooldown(&self, now: i64) -> i64 {
        if self.blood_moon_active(now) {
            25_000 * 3 / 5
        } else {
            25_000
        }
    }

    pub(super) fn environment_fields(&self, out: &mut Value, now: i64) {
        out["hn"] = Value::Null;
        out["hnSap"] = json!(0);
        out["vt"] = Value::Null;
        if !self.advanced || self.phase != "dem" {
            return;
        }
        if let Some((begin, end)) = window(self.started, now, BLOOD_FIRST, BLOOD_EVERY, BLOOD_MS) {
            out["hn"] = json!({"bat":begin,"het":end});
        } else if let Some(elapsed) = now.checked_sub(self.started).filter(|e| *e >= 0) {
            let cycle = if elapsed < BLOOD_FIRST {
                0
            } else {
                (elapsed - BLOOD_FIRST) / BLOOD_EVERY + 1
            };
            if let Some(next) = cycle
                .checked_mul(BLOOD_EVERY)
                .and_then(|n| self.started.checked_add(BLOOD_FIRST)?.checked_add(n))
            {
                if next > now && next - now <= BLOOD_WARNING {
                    out["hnSap"] = json!(next);
                }
            }
        }
        if let Some((begin, end)) = window(self.started, now, TIDE_FIRST, TIDE_EVERY, TIDE_MS) {
            out["vt"] = json!({"bat":begin,"het":end});
        }
    }

    pub(super) fn environment_runtime(&self) -> Value {
        json!({"enabled":self.advanced,"started":self.started,
            "ma":self.members.iter().filter(|p|p.ma && !p.left).map(|p|p.id.clone()).collect::<Vec<_>>(),
            "present":self.members.iter().filter(|p|p.in_room && !p.left).map(|p|p.id.clone()).collect::<Vec<_>>(),
            "fog":self.sabotage.as_ref().is_some_and(|s|s.kind == "am_vu")})
    }

    pub(super) fn environment_sees(
        &self,
        state: &AppState,
        viewer: &Member,
        target: &Member,
        now: i64,
    ) -> bool {
        if !target.in_room || target.left || !target.alive || !viewer.in_room || viewer.left {
            return false;
        }
        if !viewer.alive || viewer.id == target.id {
            return true;
        }
        sight(
            state,
            (viewer.x, viewer.y),
            (target.x, target.y),
            viewer.ma,
            self.sabotage.as_ref().is_some_and(|s| s.kind == "am_vu"),
            self.blood_moon_active(now),
            self.advanced
                && self.phase == "dem"
                && window(self.started, now, TIDE_FIRST, TIDE_EVERY, TIDE_MS).is_some(),
        )
    }

    pub(super) fn footprint_packet(
        &self,
        state: &AppState,
        viewer: &Member,
        now: i64,
    ) -> Option<Value> {
        if !self.advanced || viewer.left || !viewer.in_room {
            return None;
        }
        let mut out = packet("chan", now);
        let ds: Vec<_> = if self.phase == "dem" {
            self.environment
                .prints
                .iter()
                .filter(|p| now >= p.at && now - p.at < SNOW_MS)
                .filter(|p| {
                    !viewer.alive
                        || sight(
                            state,
                            (viewer.x, viewer.y),
                            (p.x, p.y),
                            viewer.ma,
                            self.sabotage.as_ref().is_some_and(|s| s.kind == "am_vu"),
                            self.blood_moon_active(now),
                            window(self.started, now, TIDE_FIRST, TIDE_EVERY, TIDE_MS).is_some(),
                        )
                })
                .map(|p| json!([p.x, p.y, p.mask, (now - p.at) / 100]))
                .collect()
        } else {
            Vec::new()
        };
        out["ds"] = json!(ds);
        Some(out)
    }

    pub(super) fn advance_environment(&mut self, state: &AppState, now: i64) {
        if !self.advanced || self.phase != "dem" {
            self.environment.tracks.clear();
            self.environment.prints.clear();
            self.environment.chimes.clear();
            return;
        }
        self.environment
            .prints
            .retain(|p| now >= p.at && now - p.at < SNOW_MS);
        let Some(map) = map_def(state, MAP) else {
            return;
        };
        let snow = map["tm"]["dao"]
            .as_array()
            .and_then(|islands| {
                islands
                    .iter()
                    .position(|island| island["id"] == "tuyet_dai")
            })
            .map(|i| i as u64 + 1);
        let mut previous = std::mem::take(&mut self.environment.tracks);
        let mut rings = Vec::new();
        for p in self
            .members
            .iter()
            .filter(|p| p.alive && !p.left && p.in_room && p.boat_seat.is_none())
        {
            let Some(index) = cell(map, p.x, p.y).filter(|i| ground(map, *i)) else {
                continue;
            };
            let mut track = Track {
                x: p.x,
                y: p.y,
                at: now,
                stride: 0.0,
            };
            if let Some(old) = previous.remove(&p.id) {
                let elapsed = now.saturating_sub(old.at);
                let distance = (p.x - old.x).hypot(p.y - old.y);
                // Position packets have already passed the world movement
                // router. Large warps, lag gaps and clock reversal rebase only.
                if now >= old.at && elapsed <= 1_500 && distance <= 128.0 {
                    track.stride = old.stride + distance;
                    if elapsed > 0
                        && distance > 0.0
                        && track.stride >= SNOW_STRIDE
                        && snow.is_some_and(|snow| tile_metadata(map, "daoO", index) == Some(snow))
                    {
                        self.environment.prints.push_back(Footprint {
                            x: p.x,
                            y: p.y,
                            mask: p.mask,
                            at: now,
                        });
                        track.stride = 0.0;
                    }
                    if elapsed > 0 && distance >= 2.0 {
                        if let Some(bridge) = tile_metadata(map, "cauO", index)
                            .and_then(|i| i.checked_sub(1))
                            .map(|i| i as usize)
                            .filter(|i| {
                                map["tm"]["cau"]
                                    .as_array()
                                    .is_some_and(|bridges| *i < bridges.len())
                            })
                        {
                            let ready = self
                                .environment
                                .chimes
                                .get(&bridge)
                                .is_none_or(|at| now >= *at && now - *at >= CHIME_MS);
                            let cut =
                                self.sabotage
                                    .as_ref()
                                    .and_then(|s| s.bridge)
                                    .is_some_and(|cut| {
                                        cut == bridge
                                            && map["tm"]["cau"][bridge]["cat"]
                                                .as_array()
                                                .is_some_and(|tiles| {
                                                    tiles.iter().any(|tile| {
                                                        tile.as_u64() == Some(index as u64)
                                                    })
                                                })
                                    });
                            if ready && !cut {
                                self.environment.chimes.insert(bridge, now);
                                rings.push(bridge);
                            }
                        }
                    }
                }
            }
            self.environment.tracks.insert(p.id.clone(), track);
        }
        while self.environment.prints.len() > MAX_PRINTS {
            self.environment.prints.pop_front();
        }
        for bridge in rings {
            let middle = &map["tm"]["cau"][bridge]["giua"];
            let Some(point) = middle["x"].as_f64().zip(middle["y"].as_f64()) else {
                continue;
            };
            let mut out = packet("linh", now);
            out["cau"] = json!(bridge);
            for p in self
                .members
                .iter()
                .filter(|p| !p.left && p.in_room && near(p, point, CHIME_RANGE))
            {
                self.send(&p.id, &out);
            }
        }
        if let Some((begin, _)) = window(self.started, now, BLOOD_FIRST, BLOOD_EVERY, BLOOD_MS) {
            let slot = begin + (now - begin) / EYES_EVERY * EYES_EVERY;
            if self.environment.eyes.is_none_or(|last| slot > last) {
                self.environment.eyes = Some(slot);
                for ma in self
                    .members
                    .iter()
                    .filter(|p| p.ma && p.alive && !p.left && p.in_room)
                {
                    let mut out = packet("mat", now);
                    out["id"] = json!(ma.id);
                    for viewer in self.members.iter().filter(|p| {
                        !p.ma && p.alive && !p.left && near(p, (ma.x, ma.y), EYES_RANGE)
                    }) {
                        if self.environment_sees(state, viewer, ma, now) {
                            self.send(&viewer.id, &out);
                        }
                    }
                }
            }
        }
    }
}

/// Recipient-aware projection only: roles remain inside server runtime and
/// never enter the returned snapshot. Root serializers call this for init,
/// resync, join and every full Tâm Ma frame, so concealment removes stale IDs.
pub(in super::super) fn visible_to(
    state: &AppState,
    room: &MapRoom,
    viewer_id: &str,
    target: &OnlinePlayer,
    now: i64,
) -> bool {
    if room.map_id != MAP || viewer_id == target.id {
        return true;
    }
    if !super::visible_in_world(room, target) {
        return false;
    }
    let Some(runtime) = room.social_runtime.get("tamma") else {
        return true;
    };
    let env = &runtime["environment"];
    if runtime["phase"] != "dem" || env["enabled"] != true {
        return true;
    }
    let present = |id: &str| {
        env["present"]
            .as_array()
            .is_some_and(|ids| ids.iter().any(|v| v.as_str() == Some(id)))
    };
    if !present(viewer_id) || !present(&target.id) {
        return false;
    }
    if runtime["dead"]
        .as_array()
        .is_some_and(|ids| ids.iter().any(|v| v.as_str() == Some(viewer_id)))
    {
        return true;
    }
    let Some(viewer) = room.players.get(viewer_id) else {
        return false;
    };
    let ma = env["ma"]
        .as_array()
        .is_some_and(|ids| ids.iter().any(|v| v.as_str() == Some(viewer_id)));
    let Some(started) = env["started"].as_i64() else {
        return false;
    };
    sight(
        state,
        (viewer.x, viewer.y),
        (target.x, target.y),
        ma,
        env["fog"] == true,
        window(started, now, BLOOD_FIRST, BLOOD_EVERY, BLOOD_MS).is_some(),
        window(started, now, TIDE_FIRST, TIDE_EVERY, TIDE_MS).is_some(),
    )
}
