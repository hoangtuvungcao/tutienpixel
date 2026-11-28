//! Daily layouts from the captured public MapData.linhChiLayout implementation.
use chrono::{Datelike, TimeZone, Utc};
use serde_json::{json, Value};

#[path = "state_world_population.rs"]
mod population;

pub(crate) fn vn_day(now: i64) -> String {
    let day = Utc
        .timestamp_millis_opt(now.saturating_add(25_200_000))
        .single()
        .unwrap_or_default();
    format!("{:04}-{:02}-{:02}", day.year(), day.month(), day.day())
}

struct DailyRandom(u32);
impl DailyRandom {
    fn new(seed: &str) -> Self {
        Self(seed.encode_utf16().fold(2_166_136_261u32, |n, ch| {
            (n ^ u32::from(ch)).wrapping_mul(16_777_619)
        }))
    }
    fn next(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(1_831_565_813);
        let e = self.0;
        let mut t = (e ^ (e >> 15)).wrapping_mul(1 | e);
        t = t.wrapping_add((t ^ (t >> 7)).wrapping_mul(61 | t)) ^ t;
        f64::from(t ^ (t >> 14)) / 4_294_967_296.0
    }
    fn shuffle(&mut self, points: &[[i64; 2]]) -> Vec<[i64; 2]> {
        let mut result = points.to_vec();
        for i in (1..result.len()).rev() {
            let j = (self.next() * (i + 1) as f64).floor() as usize;
            result.swap(i, j);
        }
        result
    }
}

fn add_spaced(selected: &mut Vec<[i64; 2]>, points: &[[i64; 2]], mut count: usize) {
    for point in points {
        if count == 0 {
            break;
        }
        if selected
            .iter()
            .any(|p| (p[0] - point[0]).abs() <= 1 && (p[1] - point[1]).abs() <= 1)
        {
            continue;
        }
        selected.push(*point);
        count -= 1;
    }
}

pub(crate) fn daily_map(mut map: Value, now: i64) -> Value {
    population::enrich(&mut map);
    let Some(cfg) = map.get("linhChi") else {
        return map;
    };
    let ids = cfg["ids"].as_array().cloned().unwrap_or_default();
    let points = |key: &str| -> Vec<[i64; 2]> {
        cfg[key]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|p| Some([p[0].as_i64()?, p[1].as_i64()?]))
            .collect()
    };
    let (bo, chan) = (points("bo"), points("chan"));
    if bo.is_empty() || ids.is_empty() {
        return map;
    }
    let mut rng = DailyRandom::new(&format!(
        "linh_chi|{}|{}",
        map["id"].as_str().unwrap_or(""),
        vn_day(now)
    ));
    let min = cfg["min"].as_u64().unwrap_or(7) as usize;
    let max = cfg["max"].as_u64().unwrap_or(10) as usize;
    let count = ids
        .len()
        .min(min + (rng.next() * (max.saturating_sub(min) + 1) as f64).floor() as usize);
    let mut chosen = Vec::new();
    add_spaced(&mut chosen, &rng.shuffle(&bo), count.div_ceil(2));
    let left = count.saturating_sub(chosen.len());
    add_spaced(&mut chosen, &rng.shuffle(&chan), left);
    if chosen.len() < count {
        let left = count - chosen.len();
        let all: Vec<_> = bo.iter().chain(&chan).copied().collect();
        add_spaced(&mut chosen, &rng.shuffle(&all), left);
    }
    if let Some(props) = map["props"].as_array_mut() {
        for (i, id) in ids.iter().enumerate() {
            if let Some(prop) = props.iter_mut().find(|p| p["id"] == *id) {
                let [x, y] = chosen.get(i).copied().unwrap_or(bo[0]);
                let off = i >= chosen.len();
                prop["tx"] = json!(x);
                prop["ty"] = json!(y);
                prop["x"] = json!((x as f64 + 0.5) * 32.0);
                prop["y"] = json!((y + 1) * 32);
                prop["off"] = json!(off);
                prop["hidden"] = json!(off);
            }
        }
    }
    map
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn layouts_match_captured_public_function_and_vietnam_midnight() {
        let data: Value =
            serde_json::from_str(crate::database::seed_document_text("world_data").unwrap())
                .unwrap();
        // Golden output evaluated from the SHA256-verified captured public function.
        let day = Utc
            .with_ymd_and_hms(2026, 11, 27, 12, 0, 0)
            .unwrap()
            .timestamp_millis();
        let map = daily_map(data["MapData"]["TAN_VIEN"].clone(), day);
        let coords: Vec<_> = map["props"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|p| p["type"] == "ling_chi_prop")
            .map(|p| [p["tx"].as_i64().unwrap(), p["ty"].as_i64().unwrap()])
            .collect();
        assert_eq!(
            coords,
            vec![
                [31, 2],
                [7, 3],
                [18, 3],
                [33, 2],
                [28, 3],
                [35, 6],
                [3, 4],
                [13, 5],
                [10, 5],
                [34, 4]
            ]
        );
        let midnight = Utc
            .with_ymd_and_hms(2026, 11, 27, 17, 0, 0)
            .unwrap()
            .timestamp_millis();
        assert_eq!(vn_day(midnight - 1), "2026-11-27");
        assert_eq!(vn_day(midnight), "2026-11-28");
        let next = daily_map(data["MapData"]["TAN_VIEN"].clone(), midnight);
        assert_eq!(
            next["props"]
                .as_array()
                .unwrap()
                .iter()
                .find(|p| p["id"] == "linh_chi_1")
                .unwrap()["tx"],
            33
        );
    }
}
