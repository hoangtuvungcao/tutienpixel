//! Account-owned, fixed-key reward balances. Period receipts live separately;
//! a full inventory therefore never turns history retention into lost loot.
use super::*;

pub(super) const KEY: &str = "svRankingEscrow";
pub(super) const MAX_ITEMS: usize = 64;
pub(super) const MAX_AMOUNT: u64 = 9_007_199_254_740_991;

#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Item {
    quantity: u64,
    bound: u64,
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Escrow {
    version: u8,
    stones: u64,
    items: BTreeMap<String, Item>,
}

impl Default for Escrow {
    fn default() -> Self {
        Self {
            version: 1,
            stones: 0,
            items: BTreeMap::new(),
        }
    }
}

fn allowed_items(state: &AppState) -> BTreeSet<String> {
    let mut ids = BTreeSet::new();
    for kind in KINDS {
        for rank in 1..=prize_count(kind) {
            for female in [false, true] {
                for row in rewards(state, kind, rank, female) {
                    if let Some(id) = row["id"].as_str().filter(|id| *id != "linh_thach") {
                        if state.game_data["ITEMS"][id].is_object() {
                            ids.insert(id.to_owned());
                        }
                    }
                }
            }
        }
    }
    ids
}

fn parse(state: &AppState, save: &Value) -> anyhow::Result<Escrow> {
    let Some(value) = save["flags"].get(KEY).filter(|v| !v.is_null()) else {
        return Ok(Escrow::default());
    };
    let escrow: Escrow = serde_json::from_value(value.clone())?;
    let allowed = allowed_items(state);
    anyhow::ensure!(
        escrow.version == 1
            && escrow.stones <= MAX_AMOUNT
            && escrow.items.len() <= MAX_ITEMS
            && allowed.len() <= MAX_ITEMS
            && escrow.items.iter().all(|(id, item)| allowed.contains(id)
                && item.quantity > 0
                && item.quantity <= MAX_AMOUNT
                && item.bound <= item.quantity),
        "Invalid ranking reward escrow"
    );
    Ok(escrow)
}

fn store(save: &mut Value, escrow: &Escrow) -> anyhow::Result<()> {
    if !save["flags"].is_object() {
        save["flags"] = json!({});
    }
    if escrow.stones == 0 && escrow.items.is_empty() {
        save["flags"].as_object_mut().unwrap().remove(KEY);
    } else {
        save["flags"][KEY] = serde_json::to_value(escrow)?;
    }
    Ok(())
}

pub(super) fn pending(save: &Value) -> bool {
    let value = &save["flags"][KEY];
    value["stones"].as_u64().unwrap_or(0) > 0
        || value["items"]
            .as_object()
            .is_some_and(|items| !items.is_empty())
}

pub(super) fn reserve(state: &AppState, save: &mut Value, rows: &[Value]) -> anyhow::Result<()> {
    let mut escrow = parse(state, save)?;
    let allowed = allowed_items(state);
    anyhow::ensure!(
        allowed.len() <= MAX_ITEMS,
        "Ranking reward catalog exceeds escrow bound"
    );
    for row in rows {
        let id = row["id"]
            .as_str()
            .ok_or_else(|| anyhow::anyhow!("Invalid ranking reward"))?;
        let quantity = row["n"]
            .as_u64()
            .filter(|n| *n > 0 && *n <= u32::MAX as u64)
            .ok_or_else(|| anyhow::anyhow!("Invalid ranking reward quantity"))?;
        if id == "linh_thach" {
            escrow.stones = escrow
                .stones
                .checked_add(quantity)
                .filter(|n| *n <= MAX_AMOUNT)
                .ok_or_else(|| anyhow::anyhow!("Ranking currency escrow would overflow"))?;
        } else {
            anyhow::ensure!(allowed.contains(id), "Invalid ranking escrow item");
            let item = escrow.items.entry(id.to_owned()).or_default();
            item.quantity = item
                .quantity
                .checked_add(quantity)
                .filter(|n| *n <= MAX_AMOUNT)
                .ok_or_else(|| anyhow::anyhow!("Ranking item escrow would overflow"))?;
            if row["khoa"] == true {
                item.bound = item
                    .bound
                    .checked_add(quantity)
                    .ok_or_else(|| anyhow::anyhow!("Ranking bound escrow would overflow"))?;
            }
        }
    }
    anyhow::ensure!(
        escrow.items.len() <= MAX_ITEMS,
        "Ranking reward escrow exceeds item bound"
    );
    store(save, &escrow)
}

/// Drain whichever individual stacks fit. Bound copies move first, and every
/// subtraction shares the caller's durable account transaction with the bag.
pub(super) fn drain(state: &AppState, save: &mut Value) -> anyhow::Result<bool> {
    let mut escrow = parse(state, save)?;
    if escrow.stones == 0 && escrow.items.is_empty() {
        return Ok(false);
    }
    let mut proposed = save.clone();
    let stones = if proposed["stones"].is_null() {
        0
    } else {
        proposed["stones"]
            .as_i64()
            .filter(|n| *n >= 0)
            .ok_or_else(|| anyhow::anyhow!("Invalid ranking currency balance"))?
    };
    let currency = escrow.stones.min((i64::MAX - stones) as u64);
    if currency > 0 {
        add_stones(&mut proposed, currency as i64);
        escrow.stones -= currency;
    }
    let mut changed = currency > 0;
    for (id, item) in &mut escrow.items {
        let count = bag_item_count(&proposed, id);
        // Use the same 9,999 stack limit and native capacity check as inventory.
        let quantity = item.quantity.min(9_999_u64.saturating_sub(count as u64)) as u32;
        if quantity == 0 || !super::super::super::can_add_item(state, &proposed, id, quantity) {
            continue;
        }
        let next = count
            .checked_add(quantity)
            .ok_or_else(|| anyhow::anyhow!("Ranking inventory quantity would overflow"))?;
        let bound = item.bound.min(quantity as u64);
        let previous_bound = proposed["bound"][id]
            .as_u64()
            .unwrap_or(0)
            .min(count as u64);
        let next_bound = previous_bound
            .checked_add(bound)
            .filter(|n| *n <= next as u64)
            .ok_or_else(|| anyhow::anyhow!("Ranking inventory bound quantity would overflow"))?;
        add_bag_item(&mut proposed, id, quantity);
        if next_bound > 0 {
            if !proposed["bound"].is_object() {
                proposed["bound"] = json!({});
            }
            proposed["bound"][id] = json!(next_bound);
        }
        item.quantity -= quantity as u64;
        item.bound -= bound;
        changed = true;
    }
    if changed {
        escrow.items.retain(|_, item| item.quantity > 0);
        store(&mut proposed, &escrow)?;
        *save = proposed;
    }
    Ok(changed)
}
