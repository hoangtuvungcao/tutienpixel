//! Trusted activity staging is checked inside the exclusive account commit
//! barrier, before character, guild or canonical-instance state is published.
use crate::state::{AppState, SectRecord};
use anyhow::{ensure, Context, Result};
use serde_json::{json, Value};
use std::collections::HashMap;

const MAX_SAFE: i64 = 9_007_199_254_740_991;

pub(super) fn validate_revision(
    saves: &HashMap<String, Value>,
    guard: Option<&Value>,
) -> Result<()> {
    let Some(guard) = guard else { return Ok(()) };
    let id = guard["id"]
        .as_str()
        .filter(|s| !s.is_empty())
        .context("Missing activity revision identity")?;
    let expected = guard["revision"]
        .as_u64()
        .context("Invalid activity revision")?;
    for save in saves.values().filter(|save| save["svActivity"]["id"] == id) {
        let actual = save["svActivity"]["revision"].as_u64().unwrap_or(0);
        ensure!(actual <= expected, "Stale activity room revision");
    }
    Ok(())
}

pub(super) fn prepare_document(
    state: &AppState,
    staged: Option<&Value>,
    guard: Option<&Value>,
) -> Result<Vec<(String, Value)>> {
    let Some(staged) = staged else {
        return Ok(Vec::new());
    };
    let key = staged["key"]
        .as_str()
        .filter(|s| !s.is_empty() && s.len() <= 160)
        .context("Missing activity journal key")?;
    let value = &staged["value"];
    let id = value["id"]
        .as_str()
        .filter(|s| !s.is_empty())
        .context("Missing activity journal identity")?;
    let expected = staged["expectedRevision"]
        .as_u64()
        .context("Missing journal revision")?;
    ensure!(
        expected.checked_add(1) == value["revision"].as_u64(),
        "Activity journal revision must advance once"
    );
    if let Some(guard) = guard {
        ensure!(
            guard["id"] == id && guard["revision"].as_u64() == Some(expected),
            "Activity guard and journal disagree"
        );
    }
    match state.runtime_document(key) {
        Some(current) => {
            ensure!(
                current["id"] == id && current["revision"].as_u64() == Some(expected),
                "Stale canonical activity journal"
            );
        }
        None => ensure!(expected == 0, "Activity journal is missing"),
    }
    Ok(vec![(key.to_owned(), value.clone())])
}

/// Add authoritative offline Rift ownership without replacing a newer save or
/// clearing an already-claimed receipt. Validate the complete batch first.
pub(super) fn merge_vetnut_owned(save: &mut Value, patch: &Value) -> Result<()> {
    let Some(staged) = patch.get("vetnutOwned") else {
        return Ok(());
    };
    let staged = staged.as_object().context("Invalid Rift ownership patch")?;
    let mut flags = match save.get("flags") {
        None | Some(Value::Null) => serde_json::Map::new(),
        Some(Value::Object(flags)) => flags.clone(),
        _ => anyhow::bail!("Invalid character flags for Rift ownership"),
    };
    let mut owned = match flags.get("vetnutOwned") {
        None | Some(Value::Null) => serde_json::Map::new(),
        Some(Value::Object(owned)) => owned.clone(),
        _ => anyhow::bail!("Invalid existing Rift ownership inbox"),
    };
    for (receipt, row) in staged {
        ensure!(
            !receipt.is_empty() && receipt.len() <= 160 && row.is_object(),
            "Invalid Rift ownership receipt"
        );
        for key in ["id", "event"] {
            ensure!(
                row[key]
                    .as_str()
                    .is_some_and(|value| !value.is_empty() && value.len() <= 160),
                "Invalid Rift ownership identity"
            );
        }
        ensure!(
            row["n"]
                .as_i64()
                .is_some_and(|n| (1..=MAX_SAFE).contains(&n)),
            "Invalid Rift ownership quantity"
        );
        if let Some(existing) = owned.get(receipt) {
            ensure!(existing == row, "Conflicting Rift ownership receipt");
        } else {
            owned.insert(receipt.clone(), row.clone());
        }
    }
    flags.insert("vetnutOwned".into(), Value::Object(owned));
    save["flags"] = Value::Object(flags);
    Ok(())
}

pub(super) fn vetnut_inbox_key(id: &str) -> String {
    format!("vetnut_inbox_{id}")
}

/// Called only inside the exclusive combat account barrier. These documents
/// survive live room caches and are committed with the boss's canonical CAS.
pub(super) fn prepare_vetnut_inboxes(
    state: &AppState,
    saves: &HashMap<String, Value>,
    staged: Option<&Value>,
) -> Result<Vec<(String, Value)>> {
    let Some(staged) = staged else {
        return Ok(Vec::new());
    };
    let mut documents = Vec::new();
    for (id, patch) in staged.as_object().context("Invalid Rift inbox batch")? {
        let key = vetnut_inbox_key(id);
        ensure!(
            !id.is_empty() && key.len() <= 160 && saves.contains_key(id),
            "Missing or invalid Rift inbox owner"
        );
        ensure!(
            patch["vetnutOwned"].is_object(),
            "Missing Rift inbox receipts"
        );
        let mut inbox = state
            .runtime_document(&key)
            .unwrap_or_else(|| json!({"owner":id,"vetnutOwned":{}}));
        ensure!(
            inbox["owner"] == *id && inbox["vetnutOwned"].is_object(),
            "Invalid stored Rift inbox"
        );
        let mut save = json!({"flags":{"vetnutOwned":inbox["vetnutOwned"]}});
        merge_vetnut_owned(&mut save, patch)?;
        inbox["vetnutOwned"] = save["flags"]["vetnutOwned"].clone();
        documents.push((key, inbox));
    }
    Ok(documents)
}

pub(super) fn apply_sect_credits(sects: &mut [SectRecord], staged: Option<&Value>) -> Result<()> {
    let Some(staged) = staged else { return Ok(()) };
    for credit in staged
        .as_array()
        .context("Invalid guild settlement batch")?
    {
        let id = credit["sectId"]
            .as_str()
            .filter(|s| !s.is_empty())
            .context("Missing settlement guild")?;
        let receipt = credit["receipt"]
            .as_str()
            .filter(|s| !s.is_empty() && s.len() <= 160)
            .context("Missing guild settlement receipt")?;
        let stones = credit["stones"]
            .as_i64()
            .filter(|n| (0..=MAX_SAFE).contains(n))
            .context("Invalid guild settlement amount")?;
        // A dissolved guild has no treasury to credit; never recreate it.
        let Some(sect) = sects.iter_mut().find(|s| s.id == id) else {
            continue;
        };
        if sect.co["combatRewardReceipts"][receipt] == true {
            continue;
        }
        if let Some(linh) = credit.get("linhThu") {
            ensure!(linh.is_object(),"Invalid Linh Thu guild settlement");
            ensure!(linh["priority"].is_null()||linh["priority"].is_boolean(),"Invalid Linh Thu priority");
            ensure!(linh["result"].is_null()||matches!(linh["result"].as_str(),Some("thang"|"hoa"|"thua")),"Invalid Linh Thu result");
            ensure!(matches!(stones,0|5000|10000),"Invalid Linh Thu treasury reward");
            let next=sect.quy.checked_add(stones).filter(|n|(0..=MAX_SAFE).contains(n)).context("Linh Thu guild treasury overflow")?;
            if sect.co.is_null(){sect.co=json!({});}
            ensure!(sect.co.is_object(),"Invalid guild metadata");
            for key in ["combatRewardReceipts","linhThu"] {
                if sect.co[key].is_null(){sect.co[key]=json!({});}
                ensure!(sect.co[key].is_object(),"Invalid Linh Thu guild ledger");
            }
            if let Some(priority)=linh["priority"].as_bool(){sect.co["linhThu"]["uuTien"]=json!(priority);}
            if let Some(result)=linh["result"].as_str(){let n=sect.co["linhThu"][result].as_i64().unwrap_or(0).checked_add(1).filter(|n|(0..=MAX_SAFE).contains(n)).context("Linh Thu result counter overflow")?;sect.co["linhThu"][result]=json!(n);}
            if let Some(event)=linh.get("history"){
                ensure!(event.is_object()&&event["viec"]=="linh_thu"&&event["kq"]==linh["result"],"Invalid Linh Thu guild history");
                let mut history=sect.co["lichSu"].as_array().cloned().unwrap_or_default();history.push(event.clone());if history.len()>100{history.drain(..history.len()-100);}sect.co["lichSu"]=json!(history);
            }
            sect.quy=next;
            sect.co["combatRewardReceipts"][receipt]=json!(true);
            continue;
        }
        if let Some(lam) = credit.get("lamLang") {
            let day=lam["day"].as_i64().filter(|n|*n>=0).context("Invalid Lãm Làng day")?;
            let until=lam["buffDen"].as_i64().filter(|n|(0..=MAX_SAFE).contains(n)).context("Invalid Lãm Làng buff expiry")?;
            let members=lam["members"].as_array().context("Invalid Lãm Làng contribution batch")?;
            ensure!(members.len()<=15,"Too many Lãm Làng guild members");
            if sect.co.is_null(){sect.co=json!({});}
            ensure!(sect.co.is_object(),"Invalid guild metadata");
            for key in ["combatRewardReceipts","lamLang"] {
                if sect.co[key].is_null(){sect.co[key]=json!({});}
                ensure!(sect.co[key].is_object(),"Invalid Lãm Làng guild ledger");
            }
            let mut seen=std::collections::HashSet::new();
            let mut total=0_i64;
            for row in members {
                let id=row["id"].as_str().filter(|id|!id.is_empty()).context("Invalid Lãm Làng contribution owner")?;
                ensure!(seen.insert(id),"Duplicate Lãm Làng contribution owner");
                let amount=row["n"].as_i64().filter(|n|matches!(*n,15|60)).context("Invalid Lãm Làng contribution amount")?;
                // Removed members cannot transfer this run's contribution to
                // another guild, and a dissolved guild is never recreated.
                let Some(member)=sect.thanh_vien.iter_mut().find(|m|m["id"]==id)else{continue};
                let old=member["congHien"].as_i64().unwrap_or(0);
                let next=old.checked_add(amount).filter(|n|(0..=MAX_SAFE).contains(n)).context("Lãm Làng personal contribution overflow")?;
                member["congHien"]=json!(next);
                total=total.checked_add(amount).context("Lãm Làng contribution overflow")?;
            }
            let old=sect.co["congHien"].as_i64().unwrap_or(0);
            sect.co["congHien"]=json!(old.checked_add(total).filter(|n|(0..=MAX_SAFE).contains(n)).context("Lãm Làng guild contribution overflow")?);
            sect.co["lamLang"]["day"]=json!(day);
            let old=sect.co["lamLang"]["buffDen"].as_i64().unwrap_or(0);
            sect.co["lamLang"]["buffDen"]=json!(old.max(until));
            sect.co["combatRewardReceipts"][receipt]=json!(true);
            continue;
        }
        let next = sect
            .quy
            .checked_add(stones)
            .filter(|n| (0..=MAX_SAFE).contains(n))
            .context("Guild treasury exceeds its safe range")?;
        if sect.co.is_null() {
            sect.co = json!({});
        }
        ensure!(sect.co.is_object(), "Invalid guild metadata");
        for key in ["combatRewardReceipts", "tmc"] {
            if sect.co[key].is_null() {
                sect.co[key] = json!({});
            }
            ensure!(sect.co[key].is_object(), "Invalid guild settlement ledger");
        }
        // Three round points plus the two-point match-win bonus.
        for (key, cap) in [("diem", 5), ("thang", 1), ("hoa", 1), ("thua", 1)] {
            let amount = credit["tmc"][key]
                .as_u64()
                .filter(|n| *n <= cap)
                .context("Invalid guild match result")?;
            let old = if sect.co["tmc"][key].is_null() {
                0
            } else {
                sect.co["tmc"][key]
                    .as_u64()
                    .context("Invalid guild match counter")?
            };
            let total = old
                .checked_add(amount)
                .filter(|n| *n <= MAX_SAFE as u64)
                .context("Guild match counter overflow")?;
            sect.co["tmc"][key] = json!(total);
        }
        sect.quy = next;
        sect.co["combatRewardReceipts"][receipt] = json!(true);
    }
    Ok(())
}
