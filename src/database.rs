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

    // Migration files are versioned and recorded by SQLx, so booting a new
    // binary does not replay ad-hoc schema changes on every startup.
    sqlx::migrate::Migrator::new(migrations_dir)
        .await?
        .run(&pool)
        .await?;

    Ok(pool)
}

pub async fn seed_catalogs_to_postgres(
    pool: &PgPool,
    game_data: &Value,
    world_data: &Value,
) -> Result<()> {
    let mut transaction = pool.begin().await?;

    // Catalog JSON is the checked-in source of static game content. Seed it
    // transactionally on an empty catalog; any database error must abort boot
    // rather than leave an undetected partial seed behind.
    let item_count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM items_catalog")
        .fetch_one(&mut *transaction)
        .await?;
    if item_count == 0 {
        let items = game_data
            .get("ITEMS")
            .and_then(|v| v.as_object())
            .ok_or_else(|| anyhow::anyhow!("game_data.json has no ITEMS catalog"))?;
        for (id, def) in items {
            let name = def.get("name").and_then(|v| v.as_str()).unwrap_or(id);
            let item_type = def
                .get("type")
                .and_then(|v| v.as_str())
                .unwrap_or("vat_pham");
            let slot = def.get("slot").and_then(|v| v.as_str());
            let grade = def.get("grade").and_then(|v| v.as_str());
            sqlx::query(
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
            .execute(&mut *transaction)
            .await?;
        }
    }

    // 2. Seed 120 skills into skills_catalog
    let skill_count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM skills_catalog")
        .fetch_one(&mut *transaction)
        .await?;
    if skill_count == 0 {
        let skills = game_data
            .get("Skills_DEFS")
            .and_then(|v| v.as_object())
            .ok_or_else(|| anyhow::anyhow!("game_data.json has no Skills_DEFS catalog"))?;
        for (id, def) in skills {
            let name = def.get("name").and_then(|v| v.as_str()).unwrap_or(id);
            let element = def.get("element").and_then(|v| v.as_str());
            let shape = def.get("shape").and_then(|v| v.as_str());
            sqlx::query(
                "INSERT INTO skills_catalog (skill_id, name, element, shape, data)
                 VALUES ($1, $2, $3, $4, $5)
                 ON CONFLICT (skill_id) DO UPDATE SET data = EXCLUDED.data",
            )
            .bind(id)
            .bind(name)
            .bind(element)
            .bind(shape)
            .bind(def)
            .execute(&mut *transaction)
            .await?;
        }
    }

    // 3. Seed 30+ maps into maps_catalog
    let map_count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM maps_catalog")
        .fetch_one(&mut *transaction)
        .await?;
    if map_count == 0 {
        let maps = world_data
            .get("MapData")
            .and_then(|v| v.as_object())
            .ok_or_else(|| anyhow::anyhow!("world_data.json has no MapData catalog"))?;
        for (key, def) in maps {
            let map_id = def.get("id").and_then(|v| v.as_str()).unwrap_or(key);
            let name = def.get("name").and_then(|v| v.as_str()).unwrap_or(map_id);
            let scope = def
                .get("scope")
                .and_then(|v| v.as_str())
                .unwrap_or("shared");
            let width = def.get("width").and_then(|v| v.as_i64()).unwrap_or(40) as i32;
            let height = def.get("height").and_then(|v| v.as_i64()).unwrap_or(30) as i32;
            sqlx::query(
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
            .execute(&mut *transaction)
            .await?;
        }
    }

    transaction.commit().await?;
    Ok(())
}

pub async fn load_all_from_postgres(state: &AppState, pool: &PgPool) -> Result<()> {
    // All durable game state is read from its normalized tables in one
    // repeatable-read view. The older whole-world JSON snapshot is no longer
    // authoritative; it is retained only as a recovery artifact for operators.
    let mut transaction = pool.begin().await?;
    sqlx::query("SET TRANSACTION ISOLATION LEVEL REPEATABLE READ READ ONLY")
        .execute(&mut *transaction)
        .await?;
    let rows = sqlx::query(
        "SELECT a.user_id, a.username, a.email, a.linked_email, a.linked_email_verified,
                a.recovery_code, a.password_hash, a.token, a.is_guest, a.has_char,
                c.user_id IS NOT NULL AS has_character,
                c.map_id, c.khu, c.pos_x, c.pos_y, c.dir, c.appearance, c.save_state
         FROM accounts a
         LEFT JOIN characters c ON a.user_id = c.user_id",
    )
    .fetch_all(&mut *transaction)
    .await?;

    let sect_rows = sqlx::query(
        "SELECT id, name, faction, leader_id, leader_name, level, treasury_stones,
                notice, emblem, members, applications
         FROM sects",
    )
    .fetch_all(&mut *transaction)
    .await?;

    let market_rows = sqlx::query(
        "SELECT id, seller_id, seller_name, item_id, qty, price, created_at,
                sold, claimed, auction FROM market_listings",
    )
    .fetch_all(&mut *transaction)
    .await?;
    transaction.commit().await?;

    let postgres_empty = rows.is_empty() && sect_rows.is_empty() && market_rows.is_empty();
    let local_state_exists =
        !state.accounts.is_empty() || !state.sects.is_empty() || !state.market.is_empty();
    if rows.is_empty() && (!sect_rows.is_empty() || !market_rows.is_empty()) {
        anyhow::bail!("PostgreSQL contains market or sect rows without accounts. Refusing to replace or mix persisted state; reconcile the database from a backup first.");
    }
    // A non-empty account table makes PostgreSQL authoritative, but older or
    // manually repaired databases may have only partially migrated domains.
    // Do not clear valid local legacy rows merely because one SQL table happens
    // to be empty; require an operator to reconcile or explicitly import them.
    if !rows.is_empty() {
        if sect_rows.is_empty() && !state.sects.is_empty() {
            anyhow::bail!("PostgreSQL has accounts but no sect rows while the legacy store still has sects. Refusing to discard sect data; reconcile from a backup first.");
        }
        if market_rows.is_empty() && !state.market.is_empty() {
            anyhow::bail!("PostgreSQL has accounts but no market rows while the legacy store still has listings. Refusing to discard market data; reconcile from a backup first.");
        }
    }
    let importing = postgres_empty && local_state_exists;
    if importing && std::env::var("IMPORT_JSON_TO_POSTGRES").as_deref() != Ok("1") {
        anyhow::bail!("PostgreSQL is empty but local account, market or sect data exists. Back up both stores, then set IMPORT_JSON_TO_POSTGRES=1 once to import intentionally.");
    }

    let mut accounts = Vec::with_capacity(rows.len());
    for row in rows {
        let user_id: String = row.try_get("user_id")?;
        let username: String = row.try_get("username")?;
        let token: String = row.try_get("token")?;
        let has_character: bool = row.try_get("has_character")?;
        let (appearance, save, map_id, khu, x, y, dir) = if has_character {
            (
                row.try_get("appearance")?,
                row.try_get("save_state")?,
                row.try_get("map_id")?,
                row.try_get::<i32, _>("khu")?.max(1) as u32,
                row.try_get("pos_x")?,
                row.try_get("pos_y")?,
                row.try_get("dir")?,
            )
        } else {
            (
                json!({}),
                json!({}),
                "tan_vien".to_string(),
                1,
                272.0,
                848.0,
                0,
            )
        };
        accounts.push(AccountRecord {
            user_id,
            username,
            email: row.try_get("email")?,
            linked_email: row.try_get("linked_email")?,
            linked_email_verified: row.try_get("linked_email_verified")?,
            recovery_code: row.try_get("recovery_code")?,
            password_hash: row.try_get("password_hash")?,
            token,
            guest: row.try_get("is_guest")?,
            has_char: row.try_get("has_char")?,
            appearance,
            save,
            map_id,
            khu,
            x,
            y,
            dir,
        });
    }

    let mut sects = Vec::with_capacity(sect_rows.len());
    for row in sect_rows {
        let members: Value = row.try_get("members")?;
        let applications: Value = row.try_get("applications")?;
        sects.push(SectRecord {
            id: row.try_get("id")?,
            ten: row.try_get("name")?,
            phe: row.try_get("faction")?,
            chu_id: row.try_get("leader_id")?,
            chu_ten: row.try_get("leader_name")?,
            cap: row.try_get::<i32, _>("level")? as u32,
            quy: row.try_get("treasury_stones")?,
            thong_bao: row.try_get("notice")?,
            co: row.try_get("emblem")?,
            thanh_vien: members
                .as_array()
                .cloned()
                .ok_or_else(|| anyhow::anyhow!("PostgreSQL sect members must be a JSON array"))?,
            don_xin: applications.as_array().cloned().ok_or_else(|| {
                anyhow::anyhow!("PostgreSQL sect applications must be a JSON array")
            })?,
        });
    }

    let mut market = Vec::with_capacity(market_rows.len());
    for row in market_rows {
        market.push(MarketListing {
            id: row.try_get("id")?,
            seller_id: row.try_get("seller_id")?,
            seller_name: row.try_get("seller_name")?,
            item_id: row.try_get("item_id")?,
            qty: row.try_get::<i32, _>("qty")? as u32,
            price: row.try_get("price")?,
            created_at: row.try_get("created_at")?,
            sold: row.try_get("sold")?,
            claimed: row.try_get("claimed")?,
            auction: row.try_get("auction")?,
        });
    }

    if !importing {
        state.accounts.clear();
        state.username_index.clear();
        state.token_index.clear();
    }

    for account in accounts {
        let user_id = account.user_id.clone();
        let username = account.username.clone();
        let token = account.token.clone();
        state
            .username_index
            .insert(username.to_lowercase(), user_id.clone());
        state.token_index.insert(token, user_id.clone());
        state.accounts.insert(user_id, account);
    }

    if !importing {
        state.sects.clear();
    }
    for sect in sects {
        state.sects.insert(sect.id.clone(), sect);
    }

    if !importing {
        state.market.clear();
    }
    for listing in market {
        state.market.insert(listing.id.clone(), listing);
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
