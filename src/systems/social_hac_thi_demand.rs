//! Per-character Hắc Thị demand jars. Public publishes the rolling 24-hour
//! refill and falling prices, but not capacity, base prices or price curve.
//! Local policy: 20 units/item, linear refill, marginal price 50–100% of base.
use super::*;

const DAY: i64 = 86_400_000;
const OFFSET: i64 = 25_200_000;
pub(super) const CAPACITY: u32 = 20;
const FULL: i64 = DAY * CAPACITY as i64;

#[derive(Clone, Copy, Debug)]
pub(super) struct Jar {
    credit: i64,
    at: i64,
}

impl Jar {
    pub(super) fn available(self) -> u32 {
        (self.credit / DAY) as u32
    }

    pub(super) fn price(self, base: i64) -> i64 {
        // Integer arithmetic gives the same quote to a batch and successive
        // single-unit sales at the same authoritative timestamp.
        (base.max(0) * (FULL + self.credit) / (2 * FULL)).max(1)
    }

    pub(super) fn quote(self, base: i64, quantity: u32) -> Option<i64> {
        if quantity == 0 || quantity > self.available() {
            return None;
        }
        let mut jar = self;
        let mut total = 0i64;
        for _ in 0..quantity {
            total = total.checked_add(jar.price(base))?;
            jar.credit -= DAY;
        }
        Some(total)
    }

    pub(super) fn consume(self, save: &mut Value, id: &str, quantity: u32) {
        debug_assert!(quantity <= self.available());
        let left = self.credit - DAY * i64::from(quantity);
        if !save["hacThi"]["ho"].is_object() {
            save["hacThi"]["ho"] = json!({});
        }
        save["hacThi"]["ho"][id] = json!({
            "con":left as f64 / DAY as f64,"at":self.at,"credit":left
        });
    }
}

pub(super) fn jar(save: &Value, id: &str, now: i64) -> Jar {
    let old = &save["hacThi"]["ho"][id];
    let persisted = old["at"].as_i64().filter(|at| *at >= 0).and_then(|at| {
        let credit = old["credit"].as_i64().or_else(|| {
            old["con"]
                .as_f64()
                .filter(|n| n.is_finite() && *n >= 0.0)
                .map(|n| (n.min(CAPACITY as f64) * DAY as f64).floor() as i64)
        })?;
        Some(Jar {
            credit: credit.clamp(0, FULL),
            at,
        })
    });
    let baseline = persisted.unwrap_or_else(|| {
        // Old local saves only retained a Vietnam-day count, not the last
        // sale time. Carry those used units forward from the latest possible
        // instant of that day; never grant a fresh jar at midnight.
        let legacy = &save["hacThi"]["thuMua"];
        let used = legacy["ban"][id].as_u64().unwrap_or(0).min(CAPACITY as u64);
        let at = legacy["ngay"]
            .as_i64()
            .filter(|day| *day >= 0)
            .map(|day| {
                day.saturating_add(1)
                    .saturating_mul(DAY)
                    .saturating_sub(OFFSET + 1)
                    .min(now)
            })
            .unwrap_or(now);
        Jar {
            credit: FULL - used as i64 * DAY,
            at,
        }
    });
    let at = now.max(baseline.at);
    let elapsed = at.saturating_sub(baseline.at).min(DAY);
    Jar {
        credit: baseline
            .credit
            .saturating_add(elapsed * CAPACITY as i64)
            .min(FULL),
        at,
    }
}

pub(super) fn contributed(save: &Value, id: &str, now: i64) -> u32 {
    let day = (now + OFFSET).div_euclid(DAY);
    let native = &save["hacThi"]["congNgay"];
    let legacy = &save["hacThi"]["thuMua"];
    let count = if native["ngay"].as_i64() == Some(day) {
        native["mon"][id].as_u64().unwrap_or(0)
    } else {
        0
    }
    .max(if legacy["ngay"].as_i64() == Some(day) {
        legacy["cong"][id].as_u64().unwrap_or(0)
    } else {
        0
    });
    count.min(CAPACITY as u64) as u32
}

pub(super) fn contribute(save: &mut Value, id: &str, quantity: u32, now: i64) {
    let count = contributed(save, id, now);
    let day = (now + OFFSET).div_euclid(DAY);
    if save["hacThi"]["congNgay"]["ngay"].as_i64() != Some(day) {
        save["hacThi"]["congNgay"] = json!({"ngay":day,"mon":{}});
    }
    save["hacThi"]["congNgay"]["mon"][id] = json!(count + quantity);
}

#[cfg(test)]
#[path = "social_hac_thi_demand_tests.rs"]
mod tests;
