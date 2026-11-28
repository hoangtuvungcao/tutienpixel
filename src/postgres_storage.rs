//! One synchronous commit boundary for accounts, escrow, receipts and sects.
//! A dedicated runtime keeps SQL work independent of room/runtime locks.
use crate::state::{AccountRecord, MarketListing, SectRecord};
use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use sqlx::{Connection, PgConnection, PgPool};
use std::sync::mpsc::{self, SyncSender};

#[derive(Clone, Serialize, Deserialize)]
pub struct Snapshot {
    pub accounts: Vec<AccountRecord>,
    pub market: Vec<MarketListing>,
    pub sects: Vec<SectRecord>,
    #[serde(default)]
    pub documents: Vec<(String, serde_json::Value)>,
}

#[derive(Debug)]
pub struct CommitError {
    pub published: bool,
    pub error: String,
}

type Reply = mpsc::Sender<std::result::Result<(), CommitError>>;

#[derive(Clone)]
enum Job {
    Snapshot(Snapshot, Reply),
    PutDocument(String, serde_json::Value, Reply),
}

pub struct PostgresStorage {
    sender: SyncSender<Job>,
}

async fn connection(options: &sqlx::postgres::PgConnectOptions) -> Result<PgConnection> {
    tokio::time::timeout(std::time::Duration::from_secs(10), open_connection(options))
        .await
        .context("PostgreSQL writer connection timed out")?
}

async fn open_connection(options: &sqlx::postgres::PgConnectOptions) -> Result<PgConnection> {
    let mut connection = PgConnection::connect_with(options).await?;
    sqlx::query("SET search_path = pixel, public")
        .execute(&mut connection)
        .await?;
    let locked: bool = sqlx::query_scalar("SELECT pg_try_advisory_lock(826438219776)")
        .fetch_one(&mut connection)
        .await?;
    anyhow::ensure!(locked, "Another Pixel server already owns this database");
    sqlx::query("SET statement_timeout = '10s'")
        .execute(&mut connection)
        .await?;
    Ok(connection)
}

async fn applied(conn: &mut PgConnection, job: &Job, commit_id: &str) -> Result<bool, sqlx::Error> {
    match job {
        Job::Snapshot(_, _) => sqlx::query_scalar::<_, String>(
            "SELECT commit_id FROM game_state_commit_marker WHERE id = 1")
            .fetch_optional(conn).await
            .map(|id| id.as_deref() == Some(commit_id)),
        Job::PutDocument(key, value, _) => sqlx::query_scalar::<_, bool>(
            "SELECT EXISTS (SELECT 1 FROM runtime_documents WHERE document_key=$1 AND document_value=$2)")
            .bind(key).bind(value).fetch_one(conn).await,
    }
}

async fn write_job(
    conn: &mut PgConnection,
    job: &Job,
    commit_id: &str,
) -> std::result::Result<(), (bool, anyhow::Error)> {
    match job {
        Job::Snapshot(snapshot, _) => write_snapshot(conn, snapshot, commit_id).await,
        Job::PutDocument(key, value, _) => write_document(conn, key, value).await,
    }
}

impl PostgresStorage {
    pub fn start(pool: &PgPool) -> Result<Self> {
        let options = pool.connect_options();
        let (sender, receiver) = mpsc::sync_channel::<Job>(8);
        let (ready_tx, ready_rx) = mpsc::channel();
        std::thread::Builder::new().name("pixel-postgres-commit".into()).spawn(move || {
            let runtime = match tokio::runtime::Builder::new_current_thread().enable_all().build() {
                Ok(runtime) => runtime,
                Err(error) => { let _ = ready_tx.send(Err(error.to_string())); return; }
            };
            runtime.block_on(async move {
                let mut conn = match connection(&options).await {
                    Ok(conn) => Some(conn),
                    Err(error) => { let _ = ready_tx.send(Err(error.to_string())); return; }
                };
                let mut pending: Option<(String, Job)> = None;
                let _ = ready_tx.send(Ok(()));
                while let Ok(job) = receiver.recv() {
                    let reply = match &job {
                        Job::Snapshot(_, reply) | Job::PutDocument(_, _, reply) => reply,
                    };
                    if conn.is_none() {
                        match connection(&options).await {
                            Ok(fresh) => conn = Some(fresh),
                            Err(error) => {
                                let _ = reply.send(Err(CommitError { published: false, error: error.to_string() }));
                                continue;
                            }
                        }
                    }
                    if let Some((id, previous)) = &pending {
                        // A previous caller retained this candidate because a
                        // lost COMMIT reply left its result uncertain. Restore
                        // that exact state before accepting any newer write.
                        let recovered = match applied(conn.as_mut().unwrap(), previous, id).await {
                            Ok(true) => Ok(()),
                            Ok(false) => write_job(conn.as_mut().unwrap(), previous, id).await.map_err(|(_, error)| error),
                            Err(error) => Err(error.into()),
                        };
                        if let Err(error) = recovered {
                            if let Some(previous) = conn.take() {
                                let _ = tokio::time::timeout(std::time::Duration::from_secs(2), previous.close()).await;
                            }
                            let _ = reply.send(Err(CommitError { published: false,
                                error: format!("Previous PostgreSQL transaction awaits confirmation: {error}") }));
                            continue;
                        }
                        pending = None;
                    }
                    let commit_id = uuid::Uuid::new_v4().to_string();
                    let outcome = write_job(conn.as_mut().unwrap(), &job, &commit_id).await;
                    let result = match outcome {
                        Ok(()) => Ok(()),
                        Err((attempted_commit, error)) => {
                            // Reconnect before another write; a failed COMMIT may have
                            // reached PostgreSQL, so reconcile the intended durable value.
                            if let Some(previous) = conn.take() {
                                let _ = tokio::time::timeout(std::time::Duration::from_secs(2), previous.close()).await;
                            }
                            match connection(&options).await {
                                Ok(mut fresh) => {
                                    let applied = applied(&mut fresh, &job, &commit_id).await;
                                    conn = Some(fresh);
                                    match applied {
                                        Ok(true) => Ok(()),
                                        Ok(_) => Err(CommitError { published: false, error: error.to_string() }),
                                        Err(check) => Err(CommitError { published: attempted_commit,
                                            error: format!("{error}; cannot reconcile commit: {check}") }),
                                    }
                                }
                                Err(check) => Err(CommitError { published: attempted_commit,
                                    error: format!("{error}; database unavailable: {check}") }),
                            }
                        }
                    };
                    if result.as_ref().is_err_and(|failure| failure.published) {
                        pending = Some((commit_id, job.clone()));
                    }
                    let _ = reply.send(result);
                }
            });
        })?;
        ready_rx
            .recv()
            .context("PostgreSQL commit worker stopped")?
            .map_err(anyhow::Error::msg)?;
        Ok(Self { sender })
    }

    pub fn commit(&self, snapshot: Snapshot) -> std::result::Result<(), CommitError> {
        let (reply, result) = mpsc::channel();
        self.sender
            .send(Job::Snapshot(snapshot, reply))
            .map_err(|_| CommitError {
                published: false,
                error: "PostgreSQL commit worker stopped".into(),
            })?;
        result.recv().unwrap_or_else(|_| {
            Err(CommitError {
                published: true,
                error: "PostgreSQL commit acknowledgement was interrupted".into(),
            })
        })
    }

    pub fn put_document(
        &self,
        key: impl Into<String>,
        value: &serde_json::Value,
    ) -> std::result::Result<(), CommitError> {
        let (reply, result) = mpsc::channel();
        self.sender
            .send(Job::PutDocument(key.into(), value.clone(), reply))
            .map_err(|_| CommitError {
                published: false,
                error: "PostgreSQL commit worker stopped".into(),
            })?;
        result.recv().unwrap_or_else(|_| {
            Err(CommitError {
                published: true,
                error: "PostgreSQL document acknowledgement was interrupted".into(),
            })
        })
    }
}

async fn write_document(
    conn: &mut PgConnection,
    key: &str,
    value: &serde_json::Value,
) -> std::result::Result<(), (bool, anyhow::Error)> {
    let mut tx = conn.begin().await.map_err(|e| (false, e.into()))?;
    if let Err(error) = sqlx::query(
        "INSERT INTO runtime_documents (document_key, document_value, updated_at)
         VALUES ($1, $2, NOW())
         ON CONFLICT (document_key) DO UPDATE SET
         document_value=EXCLUDED.document_value, updated_at=EXCLUDED.updated_at",
    )
    .bind(key)
    .bind(value)
    .execute(&mut *tx)
    .await
    {
        let _ = tx.rollback().await;
        return Err((false, error.into()));
    }
    tx.commit().await.map_err(|e| (true, e.into()))
}

async fn write_snapshot(
    conn: &mut PgConnection,
    snapshot: &Snapshot,
    commit_id: &str,
) -> std::result::Result<(), (bool, anyhow::Error)> {
    let accounts = serde_json::to_value(&snapshot.accounts).map_err(|e| (false, e.into()))?;
    let market = serde_json::to_value(&snapshot.market).map_err(|e| (false, e.into()))?;
    let sects = serde_json::to_value(&snapshot.sects).map_err(|e| (false, e.into()))?;
    let mut tx = conn.begin().await.map_err(|e| (false, e.into()))?;
    let prepared: Result<()> = async {
        // Keep only the small transaction identifier needed to reconcile a
        // lost COMMIT acknowledgement. The old whole-world JSONB row is no
        // longer written; normalized tables below are the durable state.
        sqlx::query("INSERT INTO game_state_commit_marker (id,commit_id,updated_at)
            VALUES (1,$1,NOW()) ON CONFLICT(id) DO UPDATE SET
            commit_id=EXCLUDED.commit_id,updated_at=EXCLUDED.updated_at")
            .bind(commit_id).execute(&mut *tx).await?;
        sqlx::query("DELETE FROM accounts WHERE NOT (user_id = ANY(SELECT x->>'user_id' FROM jsonb_array_elements($1) x))")
            .bind(&accounts).execute(&mut *tx).await?;
        sqlx::query("INSERT INTO accounts (user_id,username,email,linked_email,linked_email_verified,recovery_code,password_hash,token,is_guest,has_char)
            SELECT x->>'user_id',x->>'username',x->>'email',x->>'linked_email',
            COALESCE((x->>'linked_email_verified')::boolean,false),x->>'recovery_code',x->>'password_hash',x->>'token',
            COALESCE((x->>'guest')::boolean,false),COALESCE((x->>'has_char')::boolean,false)
            FROM jsonb_array_elements($1) x ON CONFLICT(user_id) DO UPDATE SET
            username=EXCLUDED.username,email=EXCLUDED.email,linked_email=EXCLUDED.linked_email,
            linked_email_verified=EXCLUDED.linked_email_verified,recovery_code=EXCLUDED.recovery_code,
            password_hash=EXCLUDED.password_hash,token=EXCLUDED.token,is_guest=EXCLUDED.is_guest,
            has_char=EXCLUDED.has_char,updated_at=NOW()")
            .bind(&accounts).execute(&mut *tx).await?;
        sqlx::query("INSERT INTO characters (
            user_id,char_name,realm_id,exp,stones,sat_nghiep,co_den,linh_can,dao_path,
            map_id,khu,pos_x,pos_y,dir,bag_slots,quest_stage,kills,patrol_kills,duoc_cong,
            appearance,equipment,bag,save_state
        )
            SELECT x->>'user_id',COALESCE(x->'appearance'->>'name',x->>'username'),
            COALESCE(x->'save'->>'realm','pham_nhan'),COALESCE((x->'save'->>'exp')::numeric,0)::bigint,
            COALESCE((x->'save'->>'stones')::bigint,0),
            COALESCE((x->'save'->>'satNghiep')::int,0),COALESCE((x->'save'->>'coDen')::boolean,false),
            x->'save'->>'linhCan',x->'save'->'flags'->>'dao',x->>'map_id',COALESCE((x->>'khu')::int,1),
            (x->>'x')::float8,(x->>'y')::float8,COALESCE((x->>'dir')::int,0),
            COALESCE((x->'save'->>'bagSlots')::int,90),COALESCE((x->'save'->>'stage')::int,0),
            COALESCE((x->'save'->>'kills')::bigint,0),COALESCE((x->'save'->>'patrolKills')::bigint,0),
            COALESCE((x->'save'->>'duocCong')::bigint,0),x->'appearance',
            COALESCE(x->'save'->'equipment','{}'::jsonb),COALESCE(x->'save'->'bag','{}'::jsonb),x->'save'
            FROM jsonb_array_elements($1) x ON CONFLICT(user_id) DO UPDATE SET
            char_name=EXCLUDED.char_name,realm_id=EXCLUDED.realm_id,exp=EXCLUDED.exp,stones=EXCLUDED.stones,
            sat_nghiep=EXCLUDED.sat_nghiep,co_den=EXCLUDED.co_den,linh_can=EXCLUDED.linh_can,
            dao_path=EXCLUDED.dao_path,map_id=EXCLUDED.map_id,khu=EXCLUDED.khu,
            pos_x=EXCLUDED.pos_x,pos_y=EXCLUDED.pos_y,dir=EXCLUDED.dir,
            bag_slots=EXCLUDED.bag_slots,quest_stage=EXCLUDED.quest_stage,kills=EXCLUDED.kills,
            patrol_kills=EXCLUDED.patrol_kills,duoc_cong=EXCLUDED.duoc_cong,
            appearance=EXCLUDED.appearance,equipment=EXCLUDED.equipment,bag=EXCLUDED.bag,save_state=EXCLUDED.save_state,updated_at=NOW()")
            .bind(&accounts).execute(&mut *tx).await?;
        sqlx::query("DELETE FROM market_listings").execute(&mut *tx).await?;
        sqlx::query("INSERT INTO market_listings(id,seller_id,seller_name,item_id,qty,price,created_at,sold,claimed,auction)
            SELECT x->>'id',x->>'seller_id',x->>'seller_name',x->>'item_id',(x->>'qty')::int,
            (x->>'price')::bigint,(x->>'created_at')::bigint,COALESCE((x->>'sold')::boolean,false),
            COALESCE((x->>'claimed')::boolean,false),x->'auction' FROM jsonb_array_elements($1) x")
            .bind(&market).execute(&mut *tx).await?;
        sqlx::query("DELETE FROM sects").execute(&mut *tx).await?;
        sqlx::query("INSERT INTO sects(id,name,faction,leader_id,leader_name,level,treasury_stones,notice,emblem,members,applications)
            SELECT x->>'id',x->>'ten',x->>'phe',x->>'chu_id',x->>'chu_ten',(x->>'cap')::int,
            (x->>'quy')::bigint,x->>'thong_bao',x->'co',x->'thanh_vien',x->'don_xin' FROM jsonb_array_elements($1) x")
            .bind(&sects).execute(&mut *tx).await?;
        for (key, value) in &snapshot.documents {
            sqlx::query("INSERT INTO runtime_documents(document_key,document_value,updated_at)
                VALUES ($1,$2,NOW()) ON CONFLICT(document_key) DO UPDATE SET
                document_value=EXCLUDED.document_value,updated_at=EXCLUDED.updated_at")
                .bind(key).bind(value).execute(&mut *tx).await?;
        }
        Ok(())
    }.await;
    if let Err(error) = prepared {
        let _ = tx.rollback().await;
        return Err((false, error));
    }
    tx.commit().await.map_err(|e| (true, e.into()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state::{test_support, AppState};
    use crate::systems::social_activities::handle_at_for_postgres_test as auction;
    use serde_json::json;

    async fn reload_postgres_state(mut previous: Arc<AppState>, pool: &PgPool) -> Arc<AppState> {
        let mut restored = test_support::state();
        let mutable = Arc::get_mut(&mut restored).unwrap();
        // Keep the single SQL writer/advisory lock, but discard every in-memory
        // account and lot before loading the durable PostgreSQL snapshot.
        mutable.postgres_storage = Arc::get_mut(&mut previous).unwrap().postgres_storage.take();
        mutable.db_pool = Some(pool.clone());
        crate::database::load_all_from_postgres(&restored, pool)
            .await
            .unwrap();
        restored
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn real_postgres_commits_escrow_receipts_deletion_and_rolls_back_sql_failure() {
        let Ok(url) = std::env::var("GAME2_TEST_DATABASE_URL") else {
            eprintln!(
                "Set GAME2_TEST_DATABASE_URL to run the isolated PostgreSQL integration test"
            );
            return;
        };
        let pool = crate::database::init_postgres_pool(&url).await.unwrap();
        let catalog_state = test_support::state();
        crate::database::seed_catalogs_to_postgres(
            &pool,
            &catalog_state.game_data,
            &catalog_state.world_data,
        )
        .await
        .unwrap();
        let item_count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM items_catalog")
            .fetch_one(&pool)
            .await
            .unwrap();
        assert!(item_count > 0, "static catalog seed must be durable");

        let mut state = test_support::state();
        let account = state.create_or_get_guest("sql-owner", &Default::default());
        let mut player = test_support::player(&state);
        player.id = account.user_id.clone();
        player.user_id = account.user_id.clone();
        player.save["bag"] = json!({"linh_ngu":5});
        player.save["stones"] = json!(500);
        let mutable = Arc::get_mut(&mut state).unwrap();
        mutable.postgres_storage = Some(PostgresStorage::start(&pool).unwrap());
        mutable.db_pool = Some(pool.clone());
        assert!(
            PostgresStorage::start(&pool).is_err(),
            "another process cannot silently overwrite this server"
        );
        let document_key = format!("integration-test-{}", uuid::Uuid::new_v4());
        let document = json!({"revision": 1, "nested": {"enabled": true}});
        state
            .save_runtime_document(&document_key, &document)
            .unwrap();
        assert_eq!(
            crate::database::load_runtime_document(&pool, &document_key)
                .await
                .unwrap(),
            Some(document.clone())
        );
        let updated_document = json!({"revision": 2, "nested": {"enabled": false}});
        state
            .save_runtime_document(&document_key, &updated_document)
            .unwrap();
        assert_eq!(
            crate::database::load_runtime_document(&pool, &document_key)
                .await
                .unwrap(),
            Some(updated_document)
        );
        sqlx::query("DELETE FROM runtime_documents WHERE document_key=$1")
            .bind(&document_key)
            .execute(&pool)
            .await
            .unwrap();
        state.try_save_accounts().unwrap();
        let atomic_key = "atomic-integration-ledger";
        let atomic_document = json!({"status":"accepted","receipt":"sql-ledger-once"});
        state.transact_player_document_state(&mut player,atomic_key,&atomic_document,|p| {
            p.save["flags"]["sqlLedgerOnce"] = json!(true);
            (json!({"ok":true}),true)
        }).unwrap();
        assert_eq!(crate::database::load_runtime_document(&pool,atomic_key).await.unwrap(),Some(atomic_document.clone()));
        let saved: serde_json::Value = sqlx::query_scalar("SELECT save_state FROM characters WHERE user_id=$1")
            .bind(&player.user_id).fetch_one(&pool).await.unwrap();
        assert_eq!(saved["flags"]["sqlLedgerOnce"],true);
        sqlx::query("ALTER TABLE runtime_documents ADD CONSTRAINT completion_document CHECK(document_key <> 'atomic-integration-ledger' OR document_value->>'status' <> 'reject')")
            .execute(&pool).await.unwrap();
        let before_atomic = player.persisted_save();
        assert!(state.transact_player_document_state(&mut player,atomic_key,&json!({"status":"reject"}),|p| {
            p.save["stones"] = json!(0);
            p.save["flags"]["sqlLedgerOnce"] = json!(false);
            (json!({"ok":true}),true)
        }).is_err());
        assert_eq!(player.persisted_save(),before_atomic);
        assert_eq!(state.runtime_document(atomic_key),Some(atomic_document.clone()));
        assert_eq!(crate::database::load_runtime_document(&pool,atomic_key).await.unwrap(),Some(atomic_document));
        let saved: serde_json::Value = sqlx::query_scalar("SELECT save_state FROM characters WHERE user_id=$1")
            .bind(&player.user_id).fetch_one(&pool).await.unwrap();
        assert_eq!(saved,before_atomic);
        sqlx::query("ALTER TABLE runtime_documents DROP CONSTRAINT completion_document")
            .execute(&pool).await.unwrap();
        // Ordinary market request IDs use "cho_" plus a 64-character SHA-256
        // digest. Exercise the production handler against PostgreSQL so its
        // 68-character listing IDs cannot silently outgrow the SQL schema.
        let plain_request = json!({"itemId":"linh_ngu","qty":1,"price":20,
            "requestId":"sql-plain-market-receipt"});
        let posted = crate::systems::social_activities::handle_market_for_postgres_test(
            &state,
            &mut player,
            "market.dang",
            &plain_request,
        );
        assert_eq!(posted["ok"], true, "{posted}");
        let plain_id = posted["listingId"].as_str().unwrap();
        assert_eq!(plain_id.len(), 68);
        let stored_id: String = sqlx::query_scalar("SELECT id FROM market_listings WHERE id=$1")
            .bind(plain_id)
            .fetch_one(&pool)
            .await
            .unwrap();
        assert_eq!(stored_id, plain_id);
        assert_eq!(player.save["bag"]["linh_ngu"], 4);
        let replay = crate::systems::social_activities::handle_market_for_postgres_test(
            &state,
            &mut player,
            "market.dang",
            &plain_request,
        );
        assert_eq!(replay, posted);
        assert_eq!(player.save["bag"]["linh_ngu"], 4);
        let cancel_request = json!({"listingId":plain_id,"requestId":"sql-plain-market-cancel"});
        let cancelled = crate::systems::social_activities::handle_market_for_postgres_test(
            &state,
            &mut player,
            "market.rut",
            &cancel_request,
        );
        assert_eq!(cancelled["ok"], true, "{cancelled}");
        assert_eq!(player.save["bag"]["linh_ngu"], 5);
        let replay = crate::systems::social_activities::handle_market_for_postgres_test(
            &state,
            &mut player,
            "market.rut",
            &cancel_request,
        );
        assert_eq!(replay, cancelled);
        assert_eq!(player.save["bag"]["linh_ngu"], 5);
        let remaining: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM market_listings WHERE id=$1 AND claimed=FALSE",
        )
        .bind(plain_id)
        .fetch_one(&pool)
        .await
        .unwrap();
        assert_eq!(remaining, 0);
        let claimed: bool = sqlx::query_scalar("SELECT claimed FROM market_listings WHERE id=$1")
            .bind(plain_id)
            .fetch_one(&pool)
            .await
            .unwrap();
        assert!(
            claimed,
            "the durable cancellation receipt keeps the listing consumed"
        );
        eprintln!("PostgreSQL ordinary market: 68-character request ID, receipt replay and exactly-once cancellation passed");
        let listing = MarketListing {
            id: "sql-escrow".into(),
            seller_id: player.id.clone(),
            seller_name: player.name.clone(),
            item_id: "linh_ngu".into(),
            qty: 2,
            price: 100,
            created_at: AppState::now_ms(),
            sold: false,
            claimed: false,
            auction: Some(json!({"version":1,"probe":"auction-persisted"})),
        };
        state
            .transact_market(&mut player, |p| {
                p.save["bag"]["linh_ngu"] = json!(3);
                p.save["flags"]["sqlOnce"] = json!(true);
                state.market.insert(listing.id.clone(), listing.clone());
                (json!({"ok":true}), true)
            })
            .unwrap();
        let save: serde_json::Value =
            sqlx::query_scalar("SELECT save_state FROM characters WHERE user_id=$1")
                .bind(&account.user_id)
                .fetch_one(&pool)
                .await
                .unwrap();
        assert_eq!(save["bag"]["linh_ngu"], 3);
        assert_eq!(save["flags"]["sqlOnce"], true);
        let commit_id: String =
            sqlx::query_scalar("SELECT commit_id FROM game_state_commit_marker WHERE id=1")
                .fetch_one(&pool)
                .await
                .unwrap();
        assert!(!commit_id.is_empty());
        // The legacy whole-world row must no longer be consulted as state.
        // Deliberately make it stale in this isolated DB, then prove the
        // normalized rows remain sufficient to restore the player and escrow.
        sqlx::query(
            "UPDATE game_state_snapshot SET accounts='[]',market='[]',sects='[]' WHERE id=1",
        )
        .execute(&pool)
        .await
        .unwrap();
        let count: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM market_listings WHERE id='sql-escrow' AND qty=2",
        )
        .fetch_one(&pool)
        .await
        .unwrap();
        assert_eq!(count, 1);
        let metadata: serde_json::Value =
            sqlx::query_scalar("SELECT auction FROM market_listings WHERE id='sql-escrow'")
                .fetch_one(&pool)
                .await
                .unwrap();
        assert_eq!(metadata["probe"], "auction-persisted");
        sqlx::query("ALTER TABLE market_listings ADD CONSTRAINT completion_qty CHECK(qty<=2)")
            .execute(&pool)
            .await
            .unwrap();
        let before = player.save.clone();
        assert!(state
            .transact_market(&mut player, |p| {
                p.save["stones"] = json!(1);
                state.market.get_mut("sql-escrow").unwrap().qty = 3;
                (json!({"ok":true}), true)
            })
            .is_err());
        assert_eq!(player.save, before);
        assert_eq!(state.market.get("sql-escrow").unwrap().qty, 2);
        sqlx::query("ALTER TABLE market_listings DROP CONSTRAINT completion_qty")
            .execute(&pool)
            .await
            .unwrap();
        let reloaded = test_support::state();
        crate::database::load_all_from_postgres(&reloaded, &pool)
            .await
            .unwrap();
        assert_eq!(
            reloaded.accounts.get(&account.user_id).unwrap().save["bag"]["linh_ngu"],
            3
        );
        assert_eq!(reloaded.market.get("sql-escrow").unwrap().qty, 2);
        assert_eq!(
            reloaded
                .market
                .get("sql-escrow")
                .unwrap()
                .auction
                .as_ref()
                .unwrap()["probe"],
            "auction-persisted"
        );
        state
            .delete_account_durable(&account.user_id, &account.token)
            .unwrap();
        let count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM accounts")
            .fetch_one(&pool)
            .await
            .unwrap();
        assert_eq!(count, 0);
        let count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM market_listings")
            .fetch_one(&pool)
            .await
            .unwrap();
        assert_eq!(count, 0);
        let reloaded = test_support::state();
        crate::database::load_all_from_postgres(&reloaded, &pool)
            .await
            .unwrap();
        assert!(reloaded.accounts.is_empty());

        // Exercise the actual public-auction handler against PostgreSQL, not
        // merely an arbitrary JSON field in a synthetic market listing.
        let mut bidders = Vec::new();
        for name in ["sql-auction-a", "sql-auction-b"] {
            let account = state.create_or_get_guest(name, &Default::default());
            let mut bidder = test_support::player(&state);
            bidder.id = account.user_id.clone();
            bidder.user_id = account.user_id;
            bidder.save = account.save;
            bidder.save["stones"] = json!(1_000_000);
            bidder.save["bag"] = json!({});
            bidder.save["bound"] = json!({});
            state
                .transact_player_account(&mut bidder, |_| (json!({"ok":true}), true))
                .unwrap();
            bidders.push(bidder);
        }
        let now = chrono::NaiveDate::from_ymd_opt(2026, 11, 27)
            .unwrap()
            .and_hms_opt(0, 1, 0)
            .unwrap()
            .and_utc()
            .timestamp_millis();
        let view = auction(&state, &mut bidders[0], "daugia.xem", &json!({}), now);
        assert_eq!(view["ok"], true, "{view}");
        let lot = view["phien"]
            .as_array()
            .unwrap()
            .iter()
            .find(|lot| lot["trangThai"] == "mo")
            .unwrap()
            .clone();
        let id = lot["ma"].as_str().unwrap();
        let opening = lot["giaKhoi"].as_i64().unwrap();
        let first_packet = json!({"ma":id,"gia":opening,"requestId":"sql-auction-first"});
        let first = auction(&state, &mut bidders[0], "daugia.tra", &first_packet, now);
        assert_eq!(first["ok"], true, "{first}");
        let price = first["phien"]["toiThieu"].as_i64().unwrap();
        let winning_packet = json!({"ma":id,"gia":price,"requestId":"sql-auction-winner"});
        let winner = auction(&state, &mut bidders[1], "daugia.tra", &winning_packet, now);
        assert_eq!(winner["ok"], true, "{winner}");
        let ledger: serde_json::Value =
            sqlx::query_scalar("SELECT auction FROM market_listings WHERE id=$1")
                .bind(id)
                .fetch_one(&pool)
                .await
                .unwrap();
        assert_eq!(ledger["top"]["uid"], bidders[1].user_id);
        assert_eq!(ledger["top"]["price"], price);
        assert_eq!(ledger["refunds"][&bidders[0].user_id], opening);
        assert_eq!(ledger["receipts"].as_object().unwrap().len(), 2);
        for (bidder, debited) in bidders.iter().zip([opening, price]) {
            let balance: i64 = sqlx::query_scalar("SELECT stones FROM characters WHERE user_id=$1")
                .bind(&bidder.user_id)
                .fetch_one(&pool)
                .await
                .unwrap();
            assert_eq!(
                balance,
                1_000_000 - debited,
                "bid escrow must debit SQL wallet"
            );
        }
        state = reload_postgres_state(state, &pool).await;
        for bidder in &mut bidders {
            bidder.save = state.accounts.get(&bidder.user_id).unwrap().save.clone();
        }
        assert_eq!(
            auction(&state, &mut bidders[1], "daugia.tra", &winning_packet, now),
            winner,
            "durable receipt must replay without another debit after reload"
        );
        assert_eq!(bidders[1].save["stones"], 1_000_000 - price);
        let refund = auction(&state, &mut bidders[0], "daugia.nhan", &json!({}), now);
        assert_eq!(refund["ok"], true, "{refund}");
        assert_eq!(refund["stones"], opening);
        assert_eq!(bidders[0].save["stones"], 1_000_000);
        let end = winner["phien"]["ketThuc"].as_i64().unwrap();
        let award = auction(&state, &mut bidders[1], "daugia.nhan", &json!({}), end);
        assert_eq!(award["ok"], true, "{award}");
        let item = lot["itemId"].as_str().unwrap();
        let quantity = lot["n"].as_u64().unwrap();
        assert_eq!(bidders[1].save["bag"][item], quantity);
        assert_eq!(bidders[1].save["bound"][item], quantity);
        let ledger: serde_json::Value =
            sqlx::query_scalar("SELECT auction FROM market_listings WHERE id=$1")
                .bind(id)
                .fetch_one(&pool)
                .await
                .unwrap();
        assert_eq!(ledger["closed"], end);
        assert_eq!(ledger["winner_claimed"], true);
        assert!(ledger["refunds"].as_object().unwrap().is_empty());
        for (bidder, expected) in bidders.iter().zip([1_000_000, 1_000_000 - price]) {
            let balance: i64 = sqlx::query_scalar("SELECT stones FROM characters WHERE user_id=$1")
                .bind(&bidder.user_id)
                .fetch_one(&pool)
                .await
                .unwrap();
            assert_eq!(
                balance, expected,
                "refund and winning payment must persist in SQL"
            );
        }
        let save: serde_json::Value =
            sqlx::query_scalar("SELECT save_state FROM characters WHERE user_id=$1")
                .bind(&bidders[1].user_id)
                .fetch_one(&pool)
                .await
                .unwrap();
        assert_eq!(save["bag"][item], quantity);
        assert_eq!(save["bound"][item], quantity);
        state = reload_postgres_state(state, &pool).await;
        for bidder in &mut bidders {
            bidder.save = state.accounts.get(&bidder.user_id).unwrap().save.clone();
            let before = bidder.save.clone();
            let repeated = auction(&state, bidder, "daugia.nhan", &json!({}), end);
            assert_eq!(repeated["ok"], true, "{repeated}");
            assert_eq!(repeated["stones"], 0);
            assert_eq!(repeated["items"], json!([]));
            assert_eq!(
                bidder.save, before,
                "SQL reload must not reissue a refund or award"
            );
        }
        eprintln!("PostgreSQL public auction: bid/outbid escrow, receipt replay, refund, expiry, bound winner award and two reloads passed");

        let checkin_rules = crate::database::load_runtime_document(&pool, "daily_checkin")
            .await
            .unwrap()
            .expect("SQL bootstrap must seed the public check-in calendar");
        state
            .save_runtime_document("daily_checkin", &checkin_rules)
            .unwrap();
        let account = state.create_or_get_guest("sql-checkin", &Default::default());
        let mut checkin_player = test_support::player(&state);
        checkin_player.id = account.user_id.clone();
        checkin_player.user_id = account.user_id.clone();
        checkin_player.save["realm"] = json!("luyen_khi_7");
        checkin_player.save["stones"] = json!(0);
        checkin_player.save["flags"]["dai_hoi_ngay"] =
            json!((AppState::now_ms() + 25_200_000) / 86_400_000);
        let checkin_room = state.get_or_create_room(&checkin_player.map_id, checkin_player.khu);
        checkin_room
            .write()
            .await
            .players
            .insert(checkin_player.id.clone(), checkin_player);
        let checkin = crate::systems::social_activities::handle_social_cmd(
            &state,
            &checkin_room,
            &account.user_id,
            "phucloi.diemdanh",
            &json!({}),
        )
        .await
        .unwrap();
        assert_eq!(checkin["ok"], true, "{checkin}");
        assert_eq!(checkin["qua"], json!([{"id":"linh_thach","n":200}]));
        drop(checkin_room);
        state = reload_postgres_state(state, &pool).await;
        let persisted = state.accounts.get(&account.user_id).unwrap().save.clone();
        assert_eq!(persisted["stones"], 200);
        assert_eq!(persisted["flags"]["phuc_loi_diem_danh"]["tong"], 1);
        let mut checkin_player = test_support::player(&state);
        checkin_player.id = account.user_id.clone();
        checkin_player.user_id = account.user_id.clone();
        checkin_player.save = persisted;
        let checkin_room = state.get_or_create_room(&checkin_player.map_id, checkin_player.khu);
        checkin_room
            .write()
            .await
            .players
            .insert(checkin_player.id.clone(), checkin_player);
        let repeated = crate::systems::social_activities::handle_social_cmd(
            &state,
            &checkin_room,
            &account.user_id,
            "phucloi.diemdanh",
            &json!({}),
        )
        .await
        .unwrap();
        assert_eq!(repeated["ok"], false, "{repeated}");
        assert_eq!(
            checkin_room.read().await.players[&account.user_id].save["stones"],
            200
        );
        eprintln!("PostgreSQL check-in: exact day-one reward, durable claim and duplicate rejection after reload passed");

        assert_eq!(
            crate::database::load_runtime_document(&pool, "surveys")
                .await
                .unwrap(),
            Some(json!({"forms":[]}))
        );
        state
            .save_runtime_document(
                "surveys",
                &json!({"forms":[{"id":"sql-survey","tieuDe":"SQL survey",
                    "cau":[{"id":"rating","hoi":"Score","loai":"diem","tu":1,"den":5}]}]}),
            )
            .unwrap();
        let (_survey_rx, submitted) = {
            let mut room = checkin_room.write().await;
            let player = room.players.get_mut(&account.user_id).unwrap();
            let (tx, rx) = tokio::sync::mpsc::unbounded_channel();
            player.tx = tx;
            state
                .active_sessions
                .insert(account.user_id.clone(), "sql-survey-session".into());
            (rx, player.save.clone())
        };
        let survey_request = json!({"rid":1,"id":"sql-survey","tl":"{\"rating\":4}"});
        let accepted = crate::systems::social_activities::handle_social_cmd(
            &state,
            &checkin_room,
            &account.user_id,
            "khaosat.gui",
            &survey_request,
        )
        .await
        .unwrap();
        assert_eq!(accepted["ok"], true, "{accepted}");
        let persisted: serde_json::Value =
            sqlx::query_scalar("SELECT save_state FROM characters WHERE user_id=$1")
                .bind(&account.user_id)
                .fetch_one(&pool)
                .await
                .unwrap();
        assert_eq!(
            persisted["svSurveys"]["sql-survey"]["tl"],
            json!({"rating":4})
        );
        assert_eq!(persisted["svSurveys"]["sql-survey"]["tt"], "cho");
        assert_eq!(persisted["stones"], submitted["stones"]);
        assert_eq!(persisted["bag"], submitted["bag"]);
        drop(checkin_room);
        state = reload_postgres_state(state, &pool).await;
        let mut survey_player = test_support::player(&state);
        survey_player.id = account.user_id.clone();
        survey_player.user_id = account.user_id.clone();
        survey_player.save = state.accounts.get(&account.user_id).unwrap().save.clone();
        let (tx, _survey_reconnect_rx) = tokio::sync::mpsc::unbounded_channel();
        survey_player.tx = tx;
        state
            .active_sessions
            .insert(account.user_id.clone(), "sql-survey-session".into());
        state
            .save_runtime_document("surveys", &json!({"forms":[]}))
            .unwrap();
        let survey_room = state.get_or_create_room(&survey_player.map_id, survey_player.khu);
        survey_room
            .write()
            .await
            .players
            .insert(account.user_id.clone(), survey_player);
        let replay = crate::systems::social_activities::handle_social_cmd(
            &state,
            &survey_room,
            &account.user_id,
            "khaosat.gui",
            &survey_request,
        )
        .await
        .unwrap();
        assert_eq!(replay, accepted);
        let duplicate = crate::systems::social_activities::handle_social_cmd(
            &state,
            &survey_room,
            &account.user_id,
            "khaosat.gui",
            &json!({"rid":2,"id":"sql-survey","tl":"{\"rating\":1}"}),
        )
        .await
        .unwrap();
        assert_eq!(duplicate["ok"], false);
        assert_eq!(duplicate["daLam"], true);
        assert_eq!(
            survey_room.read().await.players[&account.user_id].save["svSurveys"],
            persisted["svSurveys"]
        );
        eprintln!("PostgreSQL survey: normalized submission committed before reply, no reward, durable replay and duplicate protection after reload passed");
    }

    use std::sync::Arc;
}
