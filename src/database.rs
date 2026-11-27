use crate::state::{AccountRecord, AppState, MarketListing, SectRecord};
use anyhow::Result;
use serde_json::{json, Value};
use sqlx::{postgres::PgPoolOptions, PgPool, Row};
use std::path::Path;
use std::time::Duration;

pub async fn init_postgres_pool(database_url: &str, migrations_dir: &Path) -> Result<PgPool> {
    let pool = PgPoolOptions::new()
        .max_connections(16)
        .acquire_timeout(Duration::from_secs(5))
        .connect(database_url)
        .await?;

    // Run the existing idempotent bootstrap atomically; SQL text may contain
    // semicolons in strings and must never be split by hand.
    let raw_sql =
        tokio::fs::read_to_string(migrations_dir.join("0001_init_tutienpixel.sql")).await?;
    let mut transaction = pool.begin().await?;
    sqlx::raw_sql(&raw_sql).execute(&mut *transaction).await?;
    sqlx::query(crate::postgres_storage::SNAPSHOT_SCHEMA).execute(&mut *transaction).await?;
    sqlx::raw_sql("ALTER TABLE accounts ALTER COLUMN recovery_code TYPE TEXT;
        ALTER TABLE market_listings ADD COLUMN IF NOT EXISTS sold BOOLEAN NOT NULL DEFAULT FALSE;
        ALTER TABLE market_listings ADD COLUMN IF NOT EXISTS claimed BOOLEAN NOT NULL DEFAULT FALSE;
        ALTER TABLE market_listings ADD COLUMN IF NOT EXISTS auction JSONB;")
        .execute(&mut *transaction).await?;
    transaction.commit().await?;

    Ok(pool)
}

pub async fn seed_catalogs_to_postgres(
    pool: &PgPool,
    game_data: &Value,
    world_data: &Value,
) -> Result<()> {
    // 1. Seed 578 items into items_catalog
    let item_count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM items_catalog")
        .fetch_one(pool)
        .await
        .unwrap_or(0);
    if item_count == 0 {
        if let Some(items) = game_data.get("ITEMS").and_then(|v| v.as_object()) {
            for (id, def) in items {
                let name = def.get("name").and_then(|v| v.as_str()).unwrap_or(id);
                let item_type = def
                    .get("type")
                    .and_then(|v| v.as_str())
                    .unwrap_or("vat_pham");
                let slot = def.get("slot").and_then(|v| v.as_str());
                let grade = def.get("grade").and_then(|v| v.as_str());
                let _ = sqlx::query(
                    "INSERT INTO items_catalog (item_id, name, item_type, slot, grade, data)
                     VALUES ($1, $2, $3, $4, $5, $6)
                     ON CONFLICT (item_id) DO UPDATE SET data = EXCLUDED.data",
                )
                .bind(id)
                .bind(name)
                .bind(item_type)
                .bind(slot)
                .bind(grade)
                .bind(def)
                .execute(pool)
                .await;
            }
        }
    }

    // 2. Seed 120 skills into skills_catalog
    let skill_count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM skills_catalog")
        .fetch_one(pool)
        .await
        .unwrap_or(0);
    if skill_count == 0 {
        if let Some(skills) = game_data.get("Skills_DEFS").and_then(|v| v.as_object()) {
            for (id, def) in skills {
                let name = def.get("name").and_then(|v| v.as_str()).unwrap_or(id);
                let element = def.get("element").and_then(|v| v.as_str());
                let shape = def.get("shape").and_then(|v| v.as_str());
                let _ = sqlx::query(
                    "INSERT INTO skills_catalog (skill_id, name, element, shape, data)
                     VALUES ($1, $2, $3, $4, $5)
                     ON CONFLICT (skill_id) DO UPDATE SET data = EXCLUDED.data",
                )
                .bind(id)
                .bind(name)
                .bind(element)
                .bind(shape)
                .bind(def)
                .execute(pool)
                .await;
            }
        }
    }

    // 3. Seed 30+ maps into maps_catalog
    let map_count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM maps_catalog")
        .fetch_one(pool)
        .await
        .unwrap_or(0);
    if map_count == 0 {
        if let Some(maps) = world_data.get("MapData").and_then(|v| v.as_object()) {
            for (key, def) in maps {
                let map_id = def.get("id").and_then(|v| v.as_str()).unwrap_or(key);
                let name = def.get("name").and_then(|v| v.as_str()).unwrap_or(map_id);
                let scope = def
                    .get("scope")
                    .and_then(|v| v.as_str())
                    .unwrap_or("shared");
                let width = def.get("width").and_then(|v| v.as_i64()).unwrap_or(40) as i32;
                let height = def.get("height").and_then(|v| v.as_i64()).unwrap_or(30) as i32;
                let _ = sqlx::query(
                    "INSERT INTO maps_catalog (map_id, name, scope, width, height, data)
                     VALUES ($1, $2, $3, $4, $5, $6)
                     ON CONFLICT (map_id) DO UPDATE SET data = EXCLUDED.data",
                )
                .bind(map_id)
                .bind(name)
                .bind(scope)
                .bind(width)
                .bind(height)
                .bind(def)
                .execute(pool)
                .await;
            }
        }
    }

    Ok(())
}

pub async fn load_all_from_postgres(state: &AppState, pool: &PgPool) -> Result<()> {
    if let Some(row) = sqlx::query("SELECT accounts,market,sects FROM game_state_snapshot WHERE id=1")
        .fetch_optional(pool).await? {
        let accounts: Vec<AccountRecord> = serde_json::from_value(row.get("accounts"))?;
        let market: Vec<MarketListing> = serde_json::from_value(row.get("market"))?;
        let sects: Vec<SectRecord> = serde_json::from_value(row.get("sects"))?;
        state.accounts.clear(); state.username_index.clear(); state.token_index.clear();
        state.market.clear(); state.sects.clear();
        for account in accounts {
            state.username_index.insert(account.username.to_lowercase(),account.user_id.clone());
            state.token_index.insert(account.token.clone(),account.user_id.clone());
            state.accounts.insert(account.user_id.clone(),account);
        }
        for listing in market { state.market.insert(listing.id.clone(),listing); }
        for sect in sects { state.sects.insert(sect.id.clone(),sect); }
        return Ok(());
    }
    let rows = sqlx::query(
        "SELECT a.user_id, a.username, a.email, a.linked_email, a.linked_email_verified,
                a.recovery_code, a.password_hash, a.token, a.is_guest, a.has_char,
                c.map_id, c.khu, c.pos_x, c.pos_y, c.dir, c.appearance, c.save_state
         FROM accounts a
         LEFT JOIN characters c ON a.user_id = c.user_id",
    )
    .fetch_all(pool)
    .await?;

    let importing = rows.is_empty() && !state.accounts.is_empty();
    if importing && std::env::var("IMPORT_JSON_TO_POSTGRES").as_deref() != Ok("1") {
        anyhow::bail!("PostgreSQL is empty but local accounts exist. Back up both stores, then set IMPORT_JSON_TO_POSTGRES=1 once to import intentionally.");
    }
    if !importing {
        state.accounts.clear();
        state.username_index.clear();
        state.token_index.clear();
    }

    for row in rows {
        let user_id: String = row.get("user_id");
        let username: String = row.get("username");
        let token: String = row.get("token");
        let acc = AccountRecord {
            user_id: user_id.clone(),
            username: username.clone(),
            email: row.get("email"),
            linked_email: row.get("linked_email"),
            linked_email_verified: row.get("linked_email_verified"),
            recovery_code: row.get("recovery_code"),
            password_hash: row.get("password_hash"),
            token: token.clone(),
            guest: row.get("is_guest"),
            has_char: row.get("has_char"),
            appearance: row
                .try_get::<Value, _>("appearance")
                .unwrap_or_else(|_| json!({})),
            save: row
                .try_get::<Value, _>("save_state")
                .unwrap_or_else(|_| json!({})),
            map_id: row
                .try_get::<String, _>("map_id")
                .unwrap_or_else(|_| "tan_vien".to_string()),
            khu: row.try_get::<i32, _>("khu").unwrap_or(1).max(1) as u32,
            x: row.try_get::<f64, _>("pos_x").unwrap_or(272.0),
            y: row.try_get::<f64, _>("pos_y").unwrap_or(848.0),
            dir: row.try_get::<i32, _>("dir").unwrap_or(0),
        };
        state
            .username_index
            .insert(username.to_lowercase(), user_id.clone());
        state.token_index.insert(token, user_id.clone());
        state.accounts.insert(user_id, acc);
    }

    let sect_rows = sqlx::query(
        "SELECT id, name, faction, leader_id, leader_name, level, treasury_stones,
                notice, emblem, members, applications
         FROM sects",
    )
    .fetch_all(pool)
    .await?;

    if !importing {
        state.sects.clear();
    }
    for row in sect_rows {
        let id: String = row.get("id");
        let members_val: Value = row.get("members");
        let apps_val: Value = row.get("applications");
        let sect = SectRecord {
            id: id.clone(),
            ten: row.get("name"),
            phe: row.get("faction"),
            chu_id: row.get("leader_id"),
            chu_ten: row.get("leader_name"),
            cap: row.get::<i32, _>("level") as u32,
            quy: row.get("treasury_stones"),
            thong_bao: row.get("notice"),
            co: row.get("emblem"),
            thanh_vien: members_val.as_array().cloned().unwrap_or_default(),
            don_xin: apps_val.as_array().cloned().unwrap_or_default(),
        };
        state.sects.insert(id, sect);
    }

    let market_rows = sqlx::query(
        "SELECT id, seller_id, seller_name, item_id, qty, price, created_at,
                sold, claimed, auction FROM market_listings",
    )
    .fetch_all(pool)
    .await?;

    if !importing {
        state.market.clear();
    }
    for row in market_rows {
        let id: String = row.get("id");
        let m = MarketListing {
            id: id.clone(),
            seller_id: row.get("seller_id"),
            seller_name: row.get("seller_name"),
            item_id: row.get("item_id"),
            qty: row.get::<i32, _>("qty") as u32,
            price: row.get("price"),
            created_at: row.get("created_at"),
            sold: row.try_get("sold").unwrap_or(false),
            claimed: row.try_get("claimed").unwrap_or(false),
            auction: row.try_get("auction").ok(),
        };
        state.market.insert(id, m);
    }

    Ok(())
}

pub async fn upsert_account_to_postgres(pool: &PgPool, acc: &AccountRecord) -> Result<()> {
    let mut transaction = pool.begin().await?;
    sqlx::query(
        "INSERT INTO accounts (
            user_id, username, email, linked_email, linked_email_verified,
            recovery_code, password_hash, token, is_guest, has_char, updated_at
        ) VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, NOW())
        ON CONFLICT (user_id) DO UPDATE SET
            username = EXCLUDED.username,
            email = EXCLUDED.email,
            linked_email = EXCLUDED.linked_email,
            linked_email_verified = EXCLUDED.linked_email_verified,
            recovery_code = EXCLUDED.recovery_code,
            password_hash = EXCLUDED.password_hash,
            token = EXCLUDED.token,
            is_guest = EXCLUDED.is_guest,
            has_char = EXCLUDED.has_char,
            updated_at = NOW()",
    )
    .bind(&acc.user_id)
    .bind(&acc.username)
    .bind(&acc.email)
    .bind(&acc.linked_email)
    .bind(acc.linked_email_verified)
    .bind(&acc.recovery_code)
    .bind(&acc.password_hash)
    .bind(&acc.token)
    .bind(acc.guest)
    .bind(acc.has_char)
    .execute(&mut *transaction)
    .await?;

    let char_name = acc
        .appearance
        .get("name")
        .and_then(|v| v.as_str())
        .unwrap_or(&acc.username);
    let realm_id = acc
        .save
        .get("realm")
        .and_then(|v| v.as_str())
        .unwrap_or("pham_nhan");
    let exp = acc.save.get("exp").and_then(|v| v.as_i64()).unwrap_or(0);
    let stones = acc.save.get("stones").and_then(|v| v.as_i64()).unwrap_or(0);
    let sat_nghiep = acc
        .save
        .get("satNghiep")
        .and_then(|v| v.as_i64())
        .unwrap_or(0) as i32;
    let co_den = acc
        .save
        .get("coDen")
        .and_then(|v| v.as_bool())
        .unwrap_or(false);
    let linh_can = acc.save.get("linhCan").and_then(|v| v.as_str());
    let dao_path = acc
        .save
        .get("flags")
        .and_then(|f| f.get("dao"))
        .and_then(|v| v.as_str());
    let bag_slots = acc
        .save
        .get("bagSlots")
        .and_then(|v| v.as_i64())
        .unwrap_or(90) as i32;
    let quest_stage = acc.save.get("stage").and_then(|v| v.as_i64()).unwrap_or(0) as i32;
    let kills = acc.save.get("kills").and_then(|v| v.as_i64()).unwrap_or(0);
    let patrol_kills = acc
        .save
        .get("patrolKills")
        .and_then(|v| v.as_i64())
        .unwrap_or(0);
    let duoc_cong = acc
        .save
        .get("duocCong")
        .and_then(|v| v.as_i64())
        .unwrap_or(0);
    let equipment = acc
        .save
        .get("equipment")
        .cloned()
        .unwrap_or_else(|| json!({}));
    let bag = acc.save.get("bag").cloned().unwrap_or_else(|| json!({}));

    sqlx::query(
        "INSERT INTO characters (
            user_id, char_name, realm_id, exp, stones, sat_nghiep, co_den,
            linh_can, dao_path, map_id, khu, pos_x, pos_y, dir,
            bag_slots, quest_stage, kills, patrol_kills, duoc_cong,
            appearance, equipment, bag, save_state, updated_at
        ) VALUES (
            $1, $2, $3, $4, $5, $6, $7,
            $8, $9, $10, $11, $12, $13, $14,
            $15, $16, $17, $18, $19,
            $20, $21, $22, $23, NOW()
        )
        ON CONFLICT (user_id) DO UPDATE SET
            char_name = EXCLUDED.char_name,
            realm_id = EXCLUDED.realm_id,
            exp = EXCLUDED.exp,
            stones = EXCLUDED.stones,
            sat_nghiep = EXCLUDED.sat_nghiep,
            co_den = EXCLUDED.co_den,
            linh_can = EXCLUDED.linh_can,
            dao_path = EXCLUDED.dao_path,
            map_id = EXCLUDED.map_id,
            khu = EXCLUDED.khu,
            pos_x = EXCLUDED.pos_x,
            pos_y = EXCLUDED.pos_y,
            dir = EXCLUDED.dir,
            bag_slots = EXCLUDED.bag_slots,
            quest_stage = EXCLUDED.quest_stage,
            kills = EXCLUDED.kills,
            patrol_kills = EXCLUDED.patrol_kills,
            duoc_cong = EXCLUDED.duoc_cong,
            appearance = EXCLUDED.appearance,
            equipment = EXCLUDED.equipment,
            bag = EXCLUDED.bag,
            save_state = EXCLUDED.save_state,
            updated_at = NOW()",
    )
    .bind(&acc.user_id)
    .bind(char_name)
    .bind(realm_id)
    .bind(exp)
    .bind(stones)
    .bind(sat_nghiep)
    .bind(co_den)
    .bind(linh_can)
    .bind(dao_path)
    .bind(&acc.map_id)
    .bind(acc.khu as i32)
    .bind(acc.x)
    .bind(acc.y)
    .bind(acc.dir)
    .bind(bag_slots)
    .bind(quest_stage)
    .bind(kills)
    .bind(patrol_kills)
    .bind(duoc_cong)
    .bind(&acc.appearance)
    .bind(&equipment)
    .bind(&bag)
    .bind(&acc.save)
    .execute(&mut *transaction)
    .await?;

    transaction.commit().await?;
    Ok(())
}

pub async fn upsert_sect_to_postgres(pool: &PgPool, sect: &SectRecord) -> Result<()> {
    sqlx::query(
        "INSERT INTO sects (
            id, name, faction, leader_id, leader_name, level,
            treasury_stones, notice, emblem, members, applications
        ) VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11)
        ON CONFLICT (id) DO UPDATE SET
            name = EXCLUDED.name,
            faction = EXCLUDED.faction,
            leader_id = EXCLUDED.leader_id,
            leader_name = EXCLUDED.leader_name,
            level = EXCLUDED.level,
            treasury_stones = EXCLUDED.treasury_stones,
            notice = EXCLUDED.notice,
            emblem = EXCLUDED.emblem,
            members = EXCLUDED.members,
            applications = EXCLUDED.applications",
    )
    .bind(&sect.id)
    .bind(&sect.ten)
    .bind(&sect.phe)
    .bind(&sect.chu_id)
    .bind(&sect.chu_ten)
    .bind(sect.cap as i32)
    .bind(sect.quy)
    .bind(&sect.thong_bao)
    .bind(&sect.co)
    .bind(json!(sect.thanh_vien))
    .bind(json!(sect.don_xin))
    .execute(pool)
    .await?;
    Ok(())
}

pub async fn get_db_stats(pool: &PgPool) -> Value {
    let accounts: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM accounts")
        .fetch_one(pool)
        .await
        .unwrap_or(0);
    let characters: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM characters")
        .fetch_one(pool)
        .await
        .unwrap_or(0);
    let sects: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM sects")
        .fetch_one(pool)
        .await
        .unwrap_or(0);
    let items: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM items_catalog")
        .fetch_one(pool)
        .await
        .unwrap_or(0);
    let skills: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM skills_catalog")
        .fetch_one(pool)
        .await
        .unwrap_or(0);
    let maps: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM maps_catalog")
        .fetch_one(pool)
        .await
        .unwrap_or(0);
    let gift_codes: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM gift_codes")
        .fetch_one(pool)
        .await
        .unwrap_or(0);

    json!({
        "ok": true,
        "engine": "PostgreSQL 16 (sqlx)",
        "database": "tutienpixel_db",
        "tables": {
            "accounts": accounts,
            "characters": characters,
            "sects": sects,
            "items_catalog": items,
            "skills_catalog": skills,
            "maps_catalog": maps,
            "gift_codes": gift_codes
        }
    })
}
