//! One synchronous commit boundary for accounts, escrow, receipts and sects.
//! A dedicated runtime keeps SQL work independent of room/runtime locks.
use crate::state::{AccountRecord, MarketListing, SectRecord};
use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use sqlx::{Connection, PgConnection, PgPool};
use std::sync::mpsc::{self, SyncSender};

pub const SNAPSHOT_SCHEMA: &str = "CREATE TABLE IF NOT EXISTS game_state_snapshot (
    id SMALLINT PRIMARY KEY CHECK (id = 1), revision BIGINT NOT NULL DEFAULT 1,
    commit_id TEXT NOT NULL, accounts JSONB NOT NULL, market JSONB NOT NULL,
    sects JSONB NOT NULL, updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW())";

#[derive(Clone, Serialize, Deserialize)]
pub struct Snapshot {
    pub accounts: Vec<AccountRecord>,
    pub market: Vec<MarketListing>,
    pub sects: Vec<SectRecord>,
}

#[derive(Debug)]
pub struct CommitError {
    pub published: bool,
    pub error: String,
}

type Job = (Snapshot, mpsc::Sender<std::result::Result<(), CommitError>>);

pub struct PostgresStorage {
    sender: SyncSender<Job>,
}

async fn connection(options: &sqlx::postgres::PgConnectOptions) -> Result<PgConnection> {
    let mut connection = PgConnection::connect_with(options).await?;
    let locked: bool = sqlx::query_scalar("SELECT pg_try_advisory_lock(826438219776)")
        .fetch_one(&mut connection)
        .await?;
    anyhow::ensure!(locked, "Another Pixel server already owns this database");
    sqlx::query("SET statement_timeout = '10s'")
        .execute(&mut connection)
        .await?;
    Ok(connection)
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
                let _ = ready_tx.send(Ok(()));
                while let Ok((snapshot, reply)) = receiver.recv() {
                    if conn.is_none() {
                        match connection(&options).await {
                            Ok(fresh) => conn = Some(fresh),
                            Err(error) => {
                                let _ = reply.send(Err(CommitError { published: false, error: error.to_string() }));
                                continue;
                            }
                        }
                    }
                    let commit_id = uuid::Uuid::new_v4().to_string();
                    let outcome = write_snapshot(conn.as_mut().unwrap(), &snapshot, &commit_id).await;
                    let result = match outcome {
                        Ok(()) => Ok(()),
                        Err((attempted_commit, error)) => {
                            // Reconnect before another write; a failed COMMIT may have
                            // reached PostgreSQL, so reconcile its durable identifier.
                            if let Some(previous) = conn.take() { let _ = previous.close().await; }
                            match connection(&options).await {
                                Ok(mut fresh) => {
                                    let applied = sqlx::query_scalar::<_, String>(
                                        "SELECT commit_id FROM game_state_snapshot WHERE id = 1")
                                        .fetch_optional(&mut fresh).await;
                                    conn = Some(fresh);
                                    match applied {
                                        Ok(Some(id)) if id == commit_id => Ok(()),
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
                    let _ = reply.send(result);
                }
            });
        })?;
        ready_rx.recv().context("PostgreSQL commit worker stopped")?
            .map_err(anyhow::Error::msg)?;
        Ok(Self { sender })
    }

    pub fn commit(&self, snapshot: Snapshot) -> std::result::Result<(), CommitError> {
        let (reply, result) = mpsc::channel();
        self.sender.send((snapshot, reply)).map_err(|_| CommitError {
            published: false, error: "PostgreSQL commit worker stopped".into(),
        })?;
        result.recv().unwrap_or_else(|_| Err(CommitError {
            published: true, error: "PostgreSQL commit acknowledgement was interrupted".into(),
        }))
    }
}

async fn write_snapshot(conn: &mut PgConnection, snapshot: &Snapshot, commit_id: &str)
    -> std::result::Result<(), (bool, anyhow::Error)>
{
    let accounts = serde_json::to_value(&snapshot.accounts).map_err(|e| (false, e.into()))?;
    let market = serde_json::to_value(&snapshot.market).map_err(|e| (false, e.into()))?;
    let sects = serde_json::to_value(&snapshot.sects).map_err(|e| (false, e.into()))?;
    let mut tx = conn.begin().await.map_err(|e| (false, e.into()))?;
    let prepared: Result<()> = async {
        sqlx::query("INSERT INTO game_state_snapshot (id,commit_id,accounts,market,sects)
            VALUES (1,$1,$2,$3,$4) ON CONFLICT(id) DO UPDATE SET
            revision=game_state_snapshot.revision+1,commit_id=EXCLUDED.commit_id,
            accounts=EXCLUDED.accounts,market=EXCLUDED.market,sects=EXCLUDED.sects,updated_at=NOW()")
            .bind(commit_id).bind(&accounts).bind(&market).bind(&sects).execute(&mut *tx).await?;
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
        sqlx::query("INSERT INTO characters (user_id,char_name,realm_id,exp,stones,map_id,khu,pos_x,pos_y,dir,appearance,equipment,bag,save_state)
            SELECT x->>'user_id',COALESCE(x->'appearance'->>'name',x->>'username'),
            COALESCE(x->'save'->>'realm','pham_nhan'),COALESCE((x->'save'->>'exp')::numeric,0)::bigint,
            COALESCE((x->'save'->>'stones')::bigint,0),x->>'map_id',(x->>'khu')::int,
            (x->>'x')::float8,(x->>'y')::float8,(x->>'dir')::int,x->'appearance',
            COALESCE(x->'save'->'equipment','{}'::jsonb),COALESCE(x->'save'->'bag','{}'::jsonb),x->'save'
            FROM jsonb_array_elements($1) x ON CONFLICT(user_id) DO UPDATE SET
            char_name=EXCLUDED.char_name,realm_id=EXCLUDED.realm_id,exp=EXCLUDED.exp,stones=EXCLUDED.stones,
            map_id=EXCLUDED.map_id,khu=EXCLUDED.khu,pos_x=EXCLUDED.pos_x,pos_y=EXCLUDED.pos_y,dir=EXCLUDED.dir,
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
    use crate::state::{test_support,AppState};
    use serde_json::json;

    #[tokio::test(flavor="multi_thread",worker_threads=2)]
    async fn real_postgres_commits_escrow_receipts_deletion_and_rolls_back_sql_failure() {
        let Ok(url)=std::env::var("GAME2_TEST_DATABASE_URL") else {
            eprintln!("Set GAME2_TEST_DATABASE_URL to run the isolated PostgreSQL integration test");return;
        };
        let pool=crate::database::init_postgres_pool(&url,&std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("migrations")).await.unwrap();
        let mut state=test_support::state();
        let account=state.create_or_get_guest("sql-owner",&Default::default());
        let mut player=test_support::player(&state);
        player.id=account.user_id.clone();player.user_id=account.user_id.clone();
        player.save["bag"]=json!({"linh_ngu":5});player.save["stones"]=json!(500);
        let mutable=Arc::get_mut(&mut state).unwrap();
        mutable.postgres_storage=Some(PostgresStorage::start(&pool).unwrap());mutable.db_pool=Some(pool.clone());
        assert!(PostgresStorage::start(&pool).is_err(),"another process cannot silently overwrite this server");
        state.try_save_accounts().unwrap();
        let listing=MarketListing{id:"sql-escrow".into(),seller_id:player.id.clone(),seller_name:player.name.clone(),
            item_id:"linh_ngu".into(),qty:2,price:100,created_at:AppState::now_ms(),sold:false,claimed:false,
            auction:Some(json!({"version":1,"probe":"auction-persisted"}))};
        state.transact_market(&mut player,|p|{
            p.save["bag"]["linh_ngu"]=json!(3);p.save["flags"]["sqlOnce"]=json!(true);
            state.market.insert(listing.id.clone(),listing.clone());(json!({"ok":true}),true)
        }).unwrap();
        let snapshot:serde_json::Value=sqlx::query_scalar("SELECT accounts FROM game_state_snapshot WHERE id=1").fetch_one(&pool).await.unwrap();
        assert_eq!(snapshot[0]["save"]["bag"]["linh_ngu"],3);
        assert_eq!(snapshot[0]["save"]["flags"]["sqlOnce"],true);
        let count:i64=sqlx::query_scalar("SELECT COUNT(*) FROM market_listings WHERE id='sql-escrow' AND qty=2").fetch_one(&pool).await.unwrap();assert_eq!(count,1);
        let auction:serde_json::Value=sqlx::query_scalar("SELECT auction FROM market_listings WHERE id='sql-escrow'").fetch_one(&pool).await.unwrap();
        assert_eq!(auction["probe"],"auction-persisted");
        sqlx::query("ALTER TABLE market_listings ADD CONSTRAINT completion_qty CHECK(qty<=2)").execute(&pool).await.unwrap();
        let before=player.save.clone();
        assert!(state.transact_market(&mut player,|p|{
            p.save["stones"]=json!(1);state.market.get_mut("sql-escrow").unwrap().qty=3;
            (json!({"ok":true}),true)
        }).is_err());
        assert_eq!(player.save,before);assert_eq!(state.market.get("sql-escrow").unwrap().qty,2);
        sqlx::query("ALTER TABLE market_listings DROP CONSTRAINT completion_qty").execute(&pool).await.unwrap();
        let reloaded=test_support::state();crate::database::load_all_from_postgres(&reloaded,&pool).await.unwrap();
        assert_eq!(reloaded.accounts.get(&account.user_id).unwrap().save["bag"]["linh_ngu"],3);
        assert_eq!(reloaded.market.get("sql-escrow").unwrap().qty,2);
        assert_eq!(reloaded.market.get("sql-escrow").unwrap().auction.as_ref().unwrap()["probe"],"auction-persisted");
        state.delete_account_durable(&account.user_id,&account.token).unwrap();
        let count:i64=sqlx::query_scalar("SELECT COUNT(*) FROM accounts").fetch_one(&pool).await.unwrap();assert_eq!(count,0);
        let count:i64=sqlx::query_scalar("SELECT COUNT(*) FROM market_listings").fetch_one(&pool).await.unwrap();assert_eq!(count,0);
        let reloaded=test_support::state();crate::database::load_all_from_postgres(&reloaded,&pool).await.unwrap();assert!(reloaded.accounts.is_empty());
    }

    use std::sync::Arc;
}
