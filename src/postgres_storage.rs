//! One synchronous commit boundary for accounts, escrow, receipts and sects.
//! A dedicated runtime keeps SQL work independent of room/runtime locks.
use crate::state::{AccountRecord, MarketListing, SectRecord};
use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use sqlx::{Connection, PgConnection, PgPool};
use std::collections::{HashMap, HashSet};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, SyncSender};
use std::sync::Arc;

#[derive(Clone, Serialize, Deserialize)]
pub struct Snapshot {
    pub accounts: Vec<AccountRecord>,
    pub market: Vec<MarketListing>,
    pub sects: Vec<SectRecord>,
    #[serde(default)]
    pub documents: Vec<(String, serde_json::Value)>,
}

#[derive(Clone, Debug)]
pub struct CommitError {
    pub published: bool,
    pub error: String,
}

type Reply = mpsc::Sender<std::result::Result<(), CommitError>>;

#[derive(Clone)]
enum Job {
    Snapshot(Snapshot, Reply),
    Accounts(Vec<AccountRecord>, Reply),
    PutDocument(String, serde_json::Value, Reply),
    Recover(Reply),
}

impl Job {
    fn reply(&self) -> Reply {
        match self {
            Self::Snapshot(_, reply)
            | Self::Accounts(_, reply)
            | Self::PutDocument(_, _, reply)
            | Self::Recover(reply) => reply.clone(),
        }
    }
}

const MAX_ACCOUNT_GROUP_JOBS: usize = 64;
const ACCOUNT_GROUP_DRAIN_BUDGET: std::time::Duration = std::time::Duration::from_millis(3);

/// Only adjacent, disjoint account patches may share a COMMIT. Keep the first
/// conflicting or non-patch job for the next iteration, preserving FIFO. Drain
/// only already queued work: a lone patch must never wait for more callers.
fn collect_account_group(
    first: Job,
    receiver: &mpsc::Receiver<Job>,
) -> (Job, Vec<Reply>, Option<Job>) {
    collect_account_group_with_window(first, receiver, ACCOUNT_GROUP_DRAIN_BUDGET)
}

fn collect_account_group_with_window(
    mut first: Job,
    receiver: &mpsc::Receiver<Job>,
    window: std::time::Duration,
) -> (Job, Vec<Reply>, Option<Job>) {
    let mut replies = vec![first.reply()];
    let Job::Accounts(accounts, _) = &mut first else {
        return (first, replies, None);
    };
    let mut ids: HashSet<String> = accounts.iter().map(|a| a.user_id.clone()).collect();
    if accounts.is_empty() || ids.len() != accounts.len() {
        return (first, replies, None);
    }
    let deadline = std::time::Instant::now() + window;
    while replies.len() < MAX_ACCOUNT_GROUP_JOBS {
        if std::time::Instant::now() >= deadline {
            break;
        }
        let next = match receiver.try_recv() {
            Ok(next) => next,
            Err(_) => break,
        };
        let Job::Accounts(next_accounts, next_reply) = &next else {
            return (first, replies, Some(next));
        };
        let next_ids: HashSet<_> = next_accounts.iter().map(|a| a.user_id.as_str()).collect();
        if next_accounts.is_empty()
            || next_ids.len() != next_accounts.len()
            || next_ids.iter().any(|id| ids.contains(*id))
        {
            return (first, replies, Some(next));
        }
        ids.extend(next_accounts.iter().map(|a| a.user_id.clone()));
        replies.push(next_reply.clone());
        if let Job::Accounts(mut next_accounts, _) = next {
            accounts.append(&mut next_accounts);
        }
    }
    (first, replies, None)
}

fn reply_to_group(replies: Vec<Reply>, result: std::result::Result<(), CommitError>) {
    for reply in replies {
        let _ = reply.send(result.clone());
    }
}

fn validate_account_patch(accounts: &[AccountRecord], previous: Option<&Snapshot>) -> Result<()> {
    let previous = previous.context("Account patch requires an initialized PostgreSQL snapshot")?;
    anyhow::ensure!(!accounts.is_empty(), "Account patch contains no accounts");
    let existing: HashSet<_> = previous
        .accounts
        .iter()
        .map(|a| a.user_id.as_str())
        .collect();
    let mut ids = HashSet::with_capacity(accounts.len());
    for account in accounts {
        anyhow::ensure!(
            ids.insert(account.user_id.as_str()),
            "Duplicate account in PostgreSQL patch"
        );
        anyhow::ensure!(
            existing.contains(account.user_id.as_str()),
            "Unknown account in PostgreSQL patch"
        );
    }
    Ok(())
}

fn apply_committed_accounts(previous: &mut Snapshot, accounts: Vec<AccountRecord>) {
    let mut updates: HashMap<_, _> = accounts
        .into_iter()
        .map(|a| (a.user_id.clone(), a))
        .collect();
    for account in &mut previous.accounts {
        if let Some(updated) = updates.remove(&account.user_id) {
            *account = updated;
        }
    }
    debug_assert!(
        updates.is_empty(),
        "validated patch must only update existing accounts"
    );
}

pub struct PostgresStorage {
    sender: SyncSender<Job>,
    authority_lost: Arc<AtomicBool>,
}

struct AuthorityGuard(Arc<AtomicBool>);

impl Drop for AuthorityGuard {
    fn drop(&mut self) {
        self.0.store(true, Ordering::Release);
    }
}

async fn connection(options: &sqlx::postgres::PgConnectOptions) -> Result<PgConnection> {
    tokio::time::timeout(std::time::Duration::from_secs(10), open_connection(options))
        .await
        .context("PostgreSQL writer connection timed out")?
}

async fn open_connection(options: &sqlx::postgres::PgConnectOptions) -> Result<PgConnection> {
    let mut connection = open_read_connection(options).await?;
    let locked: bool = sqlx::query_scalar("SELECT pg_try_advisory_lock(826438219776)")
        .fetch_one(&mut connection)
        .await?;
    anyhow::ensure!(locked, "Another Pixel server already owns this database");
    Ok(connection)
}

async fn open_read_connection(options: &sqlx::postgres::PgConnectOptions) -> Result<PgConnection> {
    let mut connection = PgConnection::connect_with(options).await?;
    sqlx::query("SET search_path = pixel, public")
        .execute(&mut connection)
        .await?;
    sqlx::query("SET statement_timeout = '10s'")
        .execute(&mut connection)
        .await?;
    Ok(connection)
}

pub(crate) async fn check_authority(connection: &mut PgConnection) -> Result<()> {
    let owned: bool = tokio::time::timeout(
        std::time::Duration::from_secs(10),
        sqlx::query_scalar("SELECT EXISTS (SELECT 1 FROM pg_locks WHERE locktype='advisory' AND pid=pg_backend_pid() AND granted AND objsubid=1 AND ((classid::bigint << 32) | objid::bigint)=826438219776)")
            .fetch_one(connection),
    ).await.context("PostgreSQL writer authority check timed out")??;
    anyhow::ensure!(owned, "PostgreSQL writer authority was lost");
    Ok(())
}

async fn read_only_reconcile(
    options: &sqlx::postgres::PgConnectOptions,
    job: &Job,
    commit_id: &str,
) -> Result<bool> {
    let mut connection = tokio::time::timeout(
        std::time::Duration::from_secs(10),
        open_read_connection(options),
    )
    .await
    .context("PostgreSQL read-only reconciliation connection timed out")??;
    applied(&mut connection, job, commit_id).await
}

async fn applied(conn: &mut PgConnection, job: &Job, commit_id: &str) -> Result<bool> {
    let check = async {
        match job {
        Job::Snapshot(_, _) | Job::Accounts(_, _) => sqlx::query_scalar::<_, String>(
            "SELECT commit_id FROM game_state_commit_marker WHERE id = 1")
            .fetch_optional(conn).await
            .map(|id| id.as_deref() == Some(commit_id)),
        Job::PutDocument(key, value, _) => sqlx::query_scalar::<_, bool>(
            "SELECT EXISTS (SELECT 1 FROM runtime_documents WHERE document_key=$1 AND document_value=$2)")
            .bind(key).bind(value).fetch_one(conn).await,
        Job::Recover(_) => Ok(true),
    }
    };
    tokio::time::timeout(std::time::Duration::from_secs(10), check)
        .await
        .context("PostgreSQL commit reconciliation timed out")?
        .map_err(Into::into)
}

async fn write_job(
    conn: &mut PgConnection,
    job: &Job,
    commit_id: &str,
    previous: Option<&Snapshot>,
) -> std::result::Result<(), (bool, anyhow::Error)> {
    let write = async {
        match job {
            Job::Snapshot(snapshot, _) => write_snapshot(conn, snapshot, previous, commit_id).await,
            Job::Accounts(accounts, _) => {
                write_account_patch(conn, accounts, previous, commit_id).await
            }
            Job::PutDocument(key, value, _) => write_document(conn, key, value).await,
            Job::Recover(_) => Ok(()),
        }
    };
    tokio::time::timeout(std::time::Duration::from_secs(30), write)
        .await
        .unwrap_or_else(|_| {
            Err((
                true,
                anyhow::anyhow!("PostgreSQL transaction acknowledgement timed out"),
            ))
        })
}

impl PostgresStorage {
    pub fn start(pool: &PgPool) -> Result<Self> {
        let options = pool.connect_options();
        let (sender, receiver) = mpsc::sync_channel::<Job>(8);
        let (ready_tx, ready_rx) = mpsc::channel();
        let authority_lost = Arc::new(AtomicBool::new(false));
        let worker_authority_lost = authority_lost.clone();
        std::thread::Builder::new().name("pixel-postgres-commit".into()).spawn(move || {
            let _authority_guard = AuthorityGuard(worker_authority_lost.clone());
            let runtime = match tokio::runtime::Builder::new_current_thread().enable_all().build() {
                Ok(runtime) => runtime,
                Err(error) => { let _ = ready_tx.send(Err(error.to_string())); return; }
            };
            runtime.block_on(async move {
                let mut conn = match connection(&options).await {
                    Ok(conn) => Some(conn),
                    Err(error) => { let _ = ready_tx.send(Err(error.to_string())); return; }
                };
                // Schema migration and catalog seed share this exact locked
                // session. A stale pooled bootstrap must never outlive the
                // writer authority it was admitted under.
                let bootstrapped = tokio::time::timeout(
                    std::time::Duration::from_secs(60),
                    crate::database::bootstrap_postgres(conn.as_mut().unwrap()),
                ).await.context("PostgreSQL bootstrap timed out").and_then(|result|result);
                if let Err(error) = bootstrapped {
                    let _ = ready_tx.send(Err(error.to_string()));
                    return;
                }
                let _ = ready_tx.send(Ok(()));
                let mut committed_snapshot: Option<Snapshot> = None;
                let mut pending = None;
                loop {
                    let next = pending.take().map(Ok).unwrap_or_else(|| receiver.recv_timeout(std::time::Duration::from_secs(1)));
                    let job = match next {
                        Ok(job) => job,
                        Err(mpsc::RecvTimeoutError::Disconnected) => break,
                        Err(mpsc::RecvTimeoutError::Timeout) => {
                            if let Some(active) = conn.as_mut() {
                                if check_authority(active).await.is_err() {
                                    worker_authority_lost.store(true, Ordering::Release);
                                    if let Some(previous) = conn.take() {
                                        let _ = tokio::time::timeout(std::time::Duration::from_secs(2), previous.close()).await;
                                    }
                                }
                            }
                            continue;
                        }
                    };
                    let (job, replies, next) = collect_account_group(job, &receiver);
                    pending = next;
                    if conn.is_none() {
                        reply_to_group(replies, Err(CommitError { published: false,
                            error: "PostgreSQL writer authority was lost; restart from durable state before accepting writes".into() }));
                        continue;
                    }
                    // A session lock protects the loaded in-memory snapshot.
                    // Once that exact session is lost it must never reacquire
                    // the lock and overwrite a newer server's durable state.
                    if let Err(error) = check_authority(conn.as_mut().unwrap()).await {
                        worker_authority_lost.store(true, Ordering::Release);
                        if let Some(previous) = conn.take() {
                            let _ = tokio::time::timeout(std::time::Duration::from_secs(2), previous.close()).await;
                        }
                        reply_to_group(replies, Err(CommitError { published: false, error: error.to_string() }));
                        continue;
                    }
                    if matches!(job, Job::Recover(_)) {
                        reply_to_group(replies, Ok(()));
                        continue;
                    }
                    let commit_id = uuid::Uuid::new_v4().to_string();
                    let outcome = write_job(conn.as_mut().unwrap(), &job, &commit_id, committed_snapshot.as_ref()).await;
                    let result = match outcome {
                        Ok(()) => Ok(()),
                        Err((attempted_commit, error)) => {
                            match check_authority(conn.as_mut().unwrap()).await {
                                Ok(()) if !attempted_commit => Err(CommitError { published: false, error: error.to_string() }),
                                Ok(()) => match applied(conn.as_mut().unwrap(), &job, &commit_id).await {
                                    Ok(true) => Ok(()),
                                    Ok(false) => Err(CommitError { published: false, error: error.to_string() }),
                                    Err(check) => {
                                        worker_authority_lost.store(true, Ordering::Release);
                                        if let Some(previous) = conn.take() {
                                            let _ = tokio::time::timeout(std::time::Duration::from_secs(2), previous.close()).await;
                                        }
                                        Err(CommitError { published: true, error: format!("{error}; cannot reconcile commit: {check}; writer fenced until restart") })
                                    }
                                },
                                Err(check) => {
                                    worker_authority_lost.store(true, Ordering::Release);
                                    if let Some(previous) = conn.take() {
                                        let _ = tokio::time::timeout(std::time::Duration::from_secs(2), previous.close()).await;
                                    }
                                    // This connection never acquires writer authority.
                                    // A missing marker cannot prove rollback after a
                                    // replacement server has committed a newer marker.
                                    if attempted_commit && matches!(read_only_reconcile(&options, &job, &commit_id).await, Ok(true)) {
                                        Ok(())
                                    } else {
                                        Err(CommitError { published: attempted_commit, error: format!("{error}; {check}; writer fenced until restart") })
                                    }
                                }
                            }
                        }
                    };
                    if result.is_ok() {
                        match job {
                            Job::Snapshot(snapshot, _) => committed_snapshot = Some(snapshot),
                            Job::Accounts(accounts, _) => {
                                if let Some(previous) = committed_snapshot.as_mut() {
                                    apply_committed_accounts(previous, accounts);
                                }
                            }
                            _ => {}
                        }
                    }
                    reply_to_group(replies, result);
                }
                worker_authority_lost.store(true, Ordering::Release);
            });
        })?;
        ready_rx
            .recv()
            .context("PostgreSQL commit worker stopped")?
            .map_err(anyhow::Error::msg)?;
        Ok(Self {
            sender,
            authority_lost,
        })
    }

    pub fn authority_lost(&self) -> bool {
        self.authority_lost.load(Ordering::Acquire)
    }

    pub fn recover(&self) -> std::result::Result<(), CommitError> {
        crate::persistence_gate::blocking(|| {
            let (reply, result) = mpsc::channel();
            self.sender
                .send(Job::Recover(reply))
                .map_err(|_| CommitError {
                    published: false,
                    error: "PostgreSQL commit worker stopped".into(),
                })?;
            result.recv().unwrap_or_else(|_| {
                Err(CommitError {
                    published: false,
                    error: "PostgreSQL writer authority check was interrupted".into(),
                })
            })
        })
    }

    pub fn commit(&self, snapshot: Snapshot) -> std::result::Result<(), CommitError> {
        crate::persistence_gate::blocking(|| {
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
        })
    }

    /// Commit existing accounts without cloning the offline world. Callers
    /// retain their account reservation through acknowledgement and cache
    /// publication; a full-snapshot barrier must exclude concurrent legacy
    /// writers. Adjacent disjoint calls share one durable SQL transaction.
    pub fn commit_accounts(
        &self,
        accounts: Vec<AccountRecord>,
    ) -> std::result::Result<(), CommitError> {
        crate::persistence_gate::blocking(|| {
            let (reply, result) = mpsc::channel();
            self.sender
                .send(Job::Accounts(accounts, reply))
                .map_err(|_| CommitError {
                    published: false,
                    error: "PostgreSQL commit worker stopped".into(),
                })?;
            result.recv().unwrap_or_else(|_| {
                Err(CommitError {
                    published: true,
                    error: "PostgreSQL account acknowledgement was interrupted".into(),
                })
            })
        })
    }

    pub fn put_document(
        &self,
        key: impl Into<String>,
        value: &serde_json::Value,
    ) -> std::result::Result<(), CommitError> {
        crate::persistence_gate::blocking(|| {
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
         document_value=EXCLUDED.document_value, updated_at=EXCLUDED.updated_at
         WHERE runtime_documents.document_value IS DISTINCT FROM EXCLUDED.document_value",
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

fn changed_records<T: PartialEq + Serialize>(
    current: &[T],
    previous: Option<&[T]>,
    key: fn(&T) -> &str,
) -> Result<(serde_json::Value, Vec<String>)> {
    let before: HashMap<&str, &T> = previous
        .unwrap_or_default()
        .iter()
        .map(|row| (key(row), row))
        .collect();
    let current_keys: HashSet<&str> = current.iter().map(key).collect();
    anyhow::ensure!(
        current_keys.len() == current.len(),
        "Duplicate record identity in PostgreSQL snapshot"
    );
    let changed: Vec<&T> = current
        .iter()
        .filter(|row| before.get(key(row)).is_none_or(|old| *old != *row))
        .collect();
    let removed = before
        .keys()
        .filter(|id| !current_keys.contains(**id))
        .map(|id| (*id).to_owned())
        .collect();
    Ok((serde_json::to_value(changed)?, removed))
}

async fn write_snapshot(
    conn: &mut PgConnection,
    snapshot: &Snapshot,
    previous: Option<&Snapshot>,
    commit_id: &str,
) -> std::result::Result<(), (bool, anyhow::Error)> {
    let (accounts, removed_accounts) = changed_records(
        &snapshot.accounts,
        previous.map(|s| s.accounts.as_slice()),
        |row| &row.user_id,
    )
    .map_err(|e| (false, e))?;
    let (market, removed_market) = changed_records(
        &snapshot.market,
        previous.map(|s| s.market.as_slice()),
        |row| &row.id,
    )
    .map_err(|e| (false, e))?;
    let (sects, removed_sects) = changed_records(
        &snapshot.sects,
        previous.map(|s| s.sects.as_slice()),
        |row| &row.id,
    )
    .map_err(|e| (false, e))?;
    write_changes(
        conn,
        SqlChanges {
            accounts,
            removed_accounts,
            market,
            removed_market,
            sects,
            removed_sects,
            initial: previous.is_none().then_some(snapshot),
            documents: &snapshot.documents,
        },
        commit_id,
    )
    .await
}

struct SqlChanges<'a> {
    accounts: serde_json::Value,
    removed_accounts: Vec<String>,
    market: serde_json::Value,
    removed_market: Vec<String>,
    sects: serde_json::Value,
    removed_sects: Vec<String>,
    initial: Option<&'a Snapshot>,
    documents: &'a [(String, serde_json::Value)],
}

async fn write_account_patch(
    conn: &mut PgConnection,
    accounts: &[AccountRecord],
    previous: Option<&Snapshot>,
    commit_id: &str,
) -> std::result::Result<(), (bool, anyhow::Error)> {
    validate_account_patch(accounts, previous).map_err(|e| (false, e))?;
    let accounts = serde_json::to_value(accounts).map_err(|e| (false, e.into()))?;
    // A patch never infers deletions from omitted users, listings or sects.
    write_changes(
        conn,
        SqlChanges {
            accounts,
            removed_accounts: Vec::new(),
            market: serde_json::Value::Array(Vec::new()),
            removed_market: Vec::new(),
            sects: serde_json::Value::Array(Vec::new()),
            removed_sects: Vec::new(),
            initial: None,
            documents: &[],
        },
        commit_id,
    )
    .await
}

async fn write_changes(
    conn: &mut PgConnection,
    changes: SqlChanges<'_>,
    commit_id: &str,
) -> std::result::Result<(), (bool, anyhow::Error)> {
    let SqlChanges {
        accounts,
        removed_accounts,
        market,
        removed_market,
        sects,
        removed_sects,
        initial,
        documents,
    } = changes;
    let mut tx = conn.begin().await.map_err(|e| (false, e.into()))?;
    let prepared: Result<()> = async {
        // Keep only the small transaction identifier needed to reconcile a
        // lost COMMIT acknowledgement. The old whole-world JSONB row is no
        // longer written; normalized tables below are the durable state.
        sqlx::query("INSERT INTO game_state_commit_marker (id,commit_id,updated_at)
            VALUES (1,$1,NOW()) ON CONFLICT(id) DO UPDATE SET
            commit_id=EXCLUDED.commit_id,updated_at=EXCLUDED.updated_at")
            .bind(commit_id).execute(&mut *tx).await?;
        if let Some(snapshot) = initial {
            // The first snapshot establishes the canonical baseline after
            // startup; later commits delete only explicit removed IDs.
            let ids: Vec<&str> = snapshot.accounts.iter().map(|row| row.user_id.as_str()).collect();
            sqlx::query("DELETE FROM accounts WHERE NOT(user_id=ANY($1::text[]))").bind(ids).execute(&mut *tx).await?;
            let ids: Vec<&str> = snapshot.market.iter().map(|row| row.id.as_str()).collect();
            sqlx::query("DELETE FROM market_listings WHERE NOT(id=ANY($1::text[]))").bind(ids).execute(&mut *tx).await?;
            let ids: Vec<&str> = snapshot.sects.iter().map(|row| row.id.as_str()).collect();
            sqlx::query("DELETE FROM sects WHERE NOT(id=ANY($1::text[]))").bind(ids).execute(&mut *tx).await?;
        } else {
            if !removed_accounts.is_empty() {
                sqlx::query("DELETE FROM accounts WHERE user_id=ANY($1::text[])").bind(&removed_accounts).execute(&mut *tx).await?;
            }
            if !removed_market.is_empty() {
                sqlx::query("DELETE FROM market_listings WHERE id=ANY($1::text[])").bind(&removed_market).execute(&mut *tx).await?;
            }
            if !removed_sects.is_empty() {
                sqlx::query("DELETE FROM sects WHERE id=ANY($1::text[])").bind(&removed_sects).execute(&mut *tx).await?;
            }
        }
        if accounts.as_array().is_some_and(|rows|!rows.is_empty()) {
        sqlx::query("INSERT INTO accounts (user_id,username,email,linked_email,linked_email_verified,recovery_code,password_hash,token,is_guest,has_char)
            SELECT x->>'user_id',x->>'username',x->>'email',x->>'linked_email',
            COALESCE((x->>'linked_email_verified')::boolean,false),x->>'recovery_code',x->>'password_hash',x->>'token',
            COALESCE((x->>'guest')::boolean,false),COALESCE((x->>'has_char')::boolean,false)
            FROM jsonb_array_elements($1) x ON CONFLICT(user_id) DO UPDATE SET
            username=EXCLUDED.username,email=EXCLUDED.email,linked_email=EXCLUDED.linked_email,
            linked_email_verified=EXCLUDED.linked_email_verified,recovery_code=EXCLUDED.recovery_code,
            password_hash=EXCLUDED.password_hash,token=EXCLUDED.token,is_guest=EXCLUDED.is_guest,
            has_char=EXCLUDED.has_char,updated_at=NOW()
            WHERE (accounts.username,accounts.email,accounts.linked_email,accounts.linked_email_verified,accounts.recovery_code,accounts.password_hash,accounts.token,accounts.is_guest,accounts.has_char)
                IS DISTINCT FROM (EXCLUDED.username,EXCLUDED.email,EXCLUDED.linked_email,EXCLUDED.linked_email_verified,EXCLUDED.recovery_code,EXCLUDED.password_hash,EXCLUDED.token,EXCLUDED.is_guest,EXCLUDED.has_char)")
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
            appearance=EXCLUDED.appearance,equipment=EXCLUDED.equipment,bag=EXCLUDED.bag,save_state=EXCLUDED.save_state,updated_at=NOW()
            WHERE (characters.char_name,characters.map_id,characters.khu,characters.pos_x,characters.pos_y,characters.dir,characters.appearance,characters.save_state)
                IS DISTINCT FROM (EXCLUDED.char_name,EXCLUDED.map_id,EXCLUDED.khu,EXCLUDED.pos_x,EXCLUDED.pos_y,EXCLUDED.dir,EXCLUDED.appearance,EXCLUDED.save_state)")
            .bind(&accounts).execute(&mut *tx).await?;
        }
        if market.as_array().is_some_and(|rows|!rows.is_empty()) {
        sqlx::query("INSERT INTO market_listings(id,seller_id,seller_name,item_id,qty,price,created_at,sold,claimed,auction)
            SELECT x->>'id',x->>'seller_id',x->>'seller_name',x->>'item_id',(x->>'qty')::int,
            (x->>'price')::bigint,(x->>'created_at')::bigint,COALESCE((x->>'sold')::boolean,false),
            COALESCE((x->>'claimed')::boolean,false),x->'auction' FROM jsonb_array_elements($1) x
            ON CONFLICT(id) DO UPDATE SET seller_id=EXCLUDED.seller_id,seller_name=EXCLUDED.seller_name,item_id=EXCLUDED.item_id,
            qty=EXCLUDED.qty,price=EXCLUDED.price,created_at=EXCLUDED.created_at,sold=EXCLUDED.sold,claimed=EXCLUDED.claimed,auction=EXCLUDED.auction")
            .bind(&market).execute(&mut *tx).await?;
        }
        if sects.as_array().is_some_and(|rows|!rows.is_empty()) {
        sqlx::query("INSERT INTO sects(id,name,faction,leader_id,leader_name,level,treasury_stones,notice,emblem,members,applications)
            SELECT x->>'id',x->>'ten',x->>'phe',x->>'chu_id',x->>'chu_ten',(x->>'cap')::int,
            (x->>'quy')::bigint,x->>'thong_bao',x->'co',x->'thanh_vien',x->'don_xin' FROM jsonb_array_elements($1) x
            ON CONFLICT(id) DO UPDATE SET name=EXCLUDED.name,faction=EXCLUDED.faction,leader_id=EXCLUDED.leader_id,leader_name=EXCLUDED.leader_name,
            level=EXCLUDED.level,treasury_stones=EXCLUDED.treasury_stones,notice=EXCLUDED.notice,emblem=EXCLUDED.emblem,members=EXCLUDED.members,applications=EXCLUDED.applications")
            .bind(&sects).execute(&mut *tx).await?;
        }
        for (key, value) in documents {
            sqlx::query("INSERT INTO runtime_documents(document_key,document_value,updated_at)
                VALUES ($1,$2,NOW()) ON CONFLICT(document_key) DO UPDATE SET
                document_value=EXCLUDED.document_value,updated_at=EXCLUDED.updated_at
                WHERE runtime_documents.document_value IS DISTINCT FROM EXCLUDED.document_value")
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

    fn patch_fixture(count: usize) -> Snapshot {
        let state = test_support::state();
        Snapshot {
            accounts: (0..count)
                .map(|index| {
                    state
                        .create_or_get_guest(&format!("patch-fixture-{index}"), &Default::default())
                })
                .collect(),
            market: Vec::new(),
            sects: Vec::new(),
            documents: Vec::new(),
        }
    }

    fn patch_job(
        account: AccountRecord,
    ) -> (Job, mpsc::Receiver<std::result::Result<(), CommitError>>) {
        let (reply, receiver) = mpsc::channel();
        (Job::Accounts(vec![account], reply), receiver)
    }

    #[test]
    fn account_patch_requires_initialized_unique_existing_accounts() {
        let snapshot = patch_fixture(2);
        assert!(validate_account_patch(&snapshot.accounts[..1], None).is_err());
        assert!(validate_account_patch(&[], Some(&snapshot)).is_err());
        assert!(validate_account_patch(&snapshot.accounts, Some(&snapshot)).is_ok());
        let duplicate = vec![snapshot.accounts[0].clone(), snapshot.accounts[0].clone()];
        assert!(validate_account_patch(&duplicate, Some(&snapshot)).is_err());
        let mut unknown = snapshot.accounts[0].clone();
        unknown.user_id = "not-in-the-loaded-world".into();
        assert!(validate_account_patch(&[unknown], Some(&snapshot)).is_err());
    }

    #[test]
    fn account_patch_advances_baseline_without_removing_unmentioned_records() {
        let original = patch_fixture(3);
        let mut baseline = original.clone();
        let mut changed = baseline.accounts[0].clone();
        changed.save["stones"] = json!(987);
        apply_committed_accounts(&mut baseline, vec![changed.clone()]);
        assert_eq!(baseline.accounts.len(), 3);
        assert_eq!(baseline.accounts[0], changed);
        assert_eq!(baseline.accounts[1..], original.accounts[1..]);
        // A later full snapshot containing old values must issue an UPDATE;
        // comparing against the pre-patch mirror would incorrectly skip it.
        let (updates, removed) =
            changed_records(&original.accounts, Some(&baseline.accounts), |row| {
                &row.user_id
            })
            .unwrap();
        assert_eq!(updates.as_array().unwrap().len(), 1);
        assert!(removed.is_empty());
    }

    #[test]
    fn account_group_stops_at_non_patch_and_preserves_fifo() {
        let snapshot = patch_fixture(3);
        let (sender, receiver) = mpsc::sync_channel(8);
        let (first, _) = patch_job(snapshot.accounts[0].clone());
        let (second, _) = patch_job(snapshot.accounts[1].clone());
        let (third, _) = patch_job(snapshot.accounts[2].clone());
        sender.send(second).unwrap();
        let (barrier_reply, _) = mpsc::channel();
        sender.send(Job::Recover(barrier_reply)).unwrap();
        sender.send(third).unwrap();
        let (group, replies, pending) =
            collect_account_group_with_window(first, &receiver, std::time::Duration::from_secs(60));
        assert!(matches!(group, Job::Accounts(ref accounts, _) if accounts.len() == 2));
        assert_eq!(replies.len(), 2);
        assert!(matches!(pending, Some(Job::Recover(_))));
        assert!(
            matches!(receiver.try_recv().unwrap(), Job::Accounts(ref accounts, _)
            if accounts[0].user_id == snapshot.accounts[2].user_id)
        );
    }

    #[test]
    fn account_group_keeps_conflicting_patch_for_the_next_commit() {
        let snapshot = patch_fixture(2);
        let (sender, receiver) = mpsc::sync_channel(8);
        let (first, _) = patch_job(snapshot.accounts[0].clone());
        let (conflicting, _) = patch_job(snapshot.accounts[0].clone());
        let (later, _) = patch_job(snapshot.accounts[1].clone());
        sender.send(conflicting).unwrap();
        sender.send(later).unwrap();
        let (group, replies, pending) =
            collect_account_group_with_window(first, &receiver, std::time::Duration::from_secs(60));
        assert!(matches!(group, Job::Accounts(ref accounts, _) if accounts.len() == 1));
        assert_eq!(replies.len(), 1);
        assert!(matches!(pending, Some(Job::Accounts(ref accounts, _))
            if accounts[0].user_id == snapshot.accounts[0].user_id));
        assert!(
            matches!(receiver.try_recv().unwrap(), Job::Accounts(ref accounts, _)
            if accounts[0].user_id == snapshot.accounts[1].user_id)
        );
    }

    #[test]
    fn account_group_does_not_wait_when_the_connected_queue_is_empty() {
        let snapshot = patch_fixture(1);
        let (_sender, receiver) = mpsc::sync_channel(8);
        let (first, result) = patch_job(snapshot.accounts[0].clone());
        // A generous drain budget must not become an intentional gather delay.
        let (group, replies, pending) =
            collect_account_group_with_window(first, &receiver, std::time::Duration::from_secs(60));
        assert!(matches!(group, Job::Accounts(ref accounts, _) if accounts.len() == 1));
        assert_eq!(replies.len(), 1);
        assert!(pending.is_none());
        reply_to_group(replies, Ok(()));
        assert!(result.recv().unwrap().is_ok());
    }

    #[test]
    fn account_group_respects_job_limit_and_delivers_every_reply() {
        let snapshot = patch_fixture(1);
        let (sender, receiver) = mpsc::sync_channel(MAX_ACCOUNT_GROUP_JOBS + 2);
        let mut results = Vec::new();
        let mut first = None;
        for index in 0..=MAX_ACCOUNT_GROUP_JOBS {
            let mut account = snapshot.accounts[0].clone();
            account.user_id = format!("group-limit-{index}");
            let (job, result) = patch_job(account);
            results.push(result);
            if index == 0 {
                first = Some(job);
            } else {
                sender.send(job).unwrap();
            }
        }
        let (group, replies, pending) = collect_account_group_with_window(
            first.unwrap(),
            &receiver,
            std::time::Duration::from_secs(60),
        );
        assert!(
            matches!(group, Job::Accounts(ref accounts, _) if accounts.len() == MAX_ACCOUNT_GROUP_JOBS)
        );
        assert_eq!(replies.len(), MAX_ACCOUNT_GROUP_JOBS);
        assert!(pending.is_none());
        assert!(
            receiver.try_recv().is_ok(),
            "the 65th job must remain queued"
        );
        reply_to_group(
            replies,
            Err(CommitError {
                published: false,
                error: "group rollback".into(),
            }),
        );
        for result in &results[..MAX_ACCOUNT_GROUP_JOBS] {
            let error = result.recv().unwrap().unwrap_err();
            assert!(!error.published);
            assert_eq!(error.error, "group rollback");
        }
    }

    #[test]
    fn account_group_shares_success_and_ambiguous_failure_with_all_callers() {
        for outcome in [
            Ok(()),
            Err(CommitError {
                published: true,
                error: "uncertain commit".into(),
            }),
        ] {
            let (first, one) = mpsc::channel();
            let (second, two) = mpsc::channel();
            let (abandoned, abandoned_result) = mpsc::channel();
            drop(abandoned_result);
            reply_to_group(vec![first, abandoned, second], outcome.clone());
            for result in [one.recv().unwrap(), two.recv().unwrap()] {
                assert_eq!(result.is_ok(), outcome.is_ok());
                if let (Err(actual), Err(expected)) = (result, &outcome) {
                    assert_eq!(actual.published, expected.published);
                    assert_eq!(actual.error, expected.error);
                }
            }
        }
    }

    async fn queued_patch_wave(
        storage: &PostgresStorage,
        pool: &PgPool,
        initial: AccountRecord,
        queued: Vec<AccountRecord>,
    ) -> Vec<std::result::Result<(), CommitError>> {
        let writer_pid: i32 = sqlx::query_scalar("SELECT pid FROM pg_locks WHERE locktype='advisory' AND granted AND objsubid=1 AND ((classid::bigint << 32) | objid::bigint)=826438219776")
            .fetch_one(pool).await.unwrap();
        let mut gate = pool.begin().await.unwrap();
        sqlx::query("LOCK TABLE game_state_commit_marker IN ACCESS EXCLUSIVE MODE")
            .execute(&mut *gate)
            .await
            .unwrap();
        let (first, first_result) = patch_job(initial);
        storage.sender.send(first).unwrap();
        let mut results = vec![first_result];
        let deadline = tokio::time::Instant::now() + std::time::Duration::from_secs(5);
        loop {
            let waiting: bool = sqlx::query_scalar("SELECT EXISTS(SELECT 1 FROM pg_stat_activity WHERE pid=$1 AND wait_event_type='Lock')")
                .bind(writer_pid).fetch_one(pool).await.unwrap();
            if waiting {
                break;
            }
            assert!(
                tokio::time::Instant::now() < deadline,
                "initial patch must wait at the controlled SQL gate"
            );
            tokio::time::sleep(std::time::Duration::from_millis(5)).await;
        }
        // These jobs are all queued before the first COMMIT is unblocked, so
        // grouping assertions do not depend on thread scheduling or timing.
        for account in queued {
            let (job, result) = patch_job(account);
            storage.sender.send(job).unwrap();
            results.push(result);
        }
        let (barrier, barrier_result) = mpsc::channel();
        storage.sender.send(Job::Recover(barrier)).unwrap();
        gate.commit().await.unwrap();
        let results = crate::persistence_gate::blocking(|| {
            results
                .into_iter()
                .map(|result| {
                    result
                        .recv_timeout(std::time::Duration::from_secs(15))
                        .expect("every patch needs an acknowledgement")
                })
                .collect()
        });
        crate::persistence_gate::blocking(|| {
            barrier_result.recv_timeout(std::time::Duration::from_secs(15))
        })
        .unwrap()
        .unwrap();
        results
    }

    async fn real_postgres_account_patch_groups(
        state: &Arc<AppState>,
        pool: &PgPool,
        first_id: &str,
        second_id: &str,
    ) {
        let storage = state.postgres_storage.as_ref().unwrap();
        let original = Snapshot {
            accounts: state.accounts.iter().map(|a| a.value().clone()).collect(),
            market: state.market.iter().map(|a| a.value().clone()).collect(),
            sects: state.sects.iter().map(|a| a.value().clone()).collect(),
            documents: Vec::new(),
        };
        storage.commit(original.clone()).unwrap();
        let first = original
            .accounts
            .iter()
            .find(|a| a.user_id == first_id)
            .unwrap()
            .clone();
        let second = original
            .accounts
            .iter()
            .find(|a| a.user_id == second_id)
            .unwrap()
            .clone();
        let counts_before: (i64, i64, i64) = sqlx::query_as("SELECT (SELECT COUNT(*) FROM accounts),(SELECT COUNT(*) FROM market_listings),(SELECT COUNT(*) FROM sects)")
            .fetch_one(pool).await.unwrap();
        sqlx::raw_sql("CREATE TABLE game2_patch_audit(user_id text,phase text,xid text);
            CREATE FUNCTION game2_patch_record() RETURNS trigger LANGUAGE plpgsql AS $$ BEGIN
                IF NEW.save_state ? '__patchProbe' THEN
                    INSERT INTO game2_patch_audit VALUES(NEW.user_id,NEW.save_state->>'__patchProbe',txid_current()::text);
                END IF; RETURN NEW; END $$;
            CREATE TRIGGER game2_patch_record AFTER UPDATE ON characters FOR EACH ROW EXECUTE FUNCTION game2_patch_record();")
            .execute(pool).await.unwrap();
        let with_phase = |account: &AccountRecord, phase: &str| {
            let mut account = account.clone();
            account.save["__patchProbe"] = json!(phase);
            account
        };
        let batch_first = with_phase(&first, "batch");
        let batch_second = with_phase(&second, "batch");
        let after = with_phase(&first, "after");
        let results = queued_patch_wave(
            storage,
            pool,
            with_phase(&first, "gate"),
            vec![batch_first.clone(), batch_second.clone(), after.clone()],
        )
        .await;
        assert_eq!(results.len(), 4);
        assert!(
            results.iter().all(|result| result.is_ok()),
            "all group callers must acknowledge success: {results:?}"
        );
        let audit: Vec<(String, String, String)> =
            sqlx::query_as("SELECT user_id,phase,xid FROM game2_patch_audit")
                .fetch_all(pool)
                .await
                .unwrap();
        let batch: Vec<_> = audit
            .iter()
            .filter(|(_, phase, _)| phase == "batch")
            .collect();
        assert_eq!(batch.len(), 2, "both disjoint patches must reach SQL");
        assert_eq!(
            batch[0].2, batch[1].2,
            "adjacent disjoint calls must share one durable transaction"
        );
        let later = audit.iter().find(|(_, phase, _)| phase == "after").unwrap();
        let gate = audit.iter().find(|(_, phase, _)| phase == "gate").unwrap();
        assert_ne!(
            later.2, batch[0].2,
            "same-account patches must not merge or reorder"
        );
        assert_ne!(gate.2, batch[0].2);
        let durable: serde_json::Value =
            sqlx::query_scalar("SELECT save_state FROM characters WHERE user_id=$1")
                .bind(first_id)
                .fetch_one(pool)
                .await
                .unwrap();
        assert_eq!(durable, after.save);
        let counts_after: (i64, i64, i64) = sqlx::query_as("SELECT (SELECT COUNT(*) FROM accounts),(SELECT COUNT(*) FROM market_listings),(SELECT COUNT(*) FROM sects)")
            .fetch_one(pool).await.unwrap();
        assert_eq!(
            counts_after, counts_before,
            "a patch cannot delete unmentioned world records"
        );

        // The cached baseline has to advance after patches: reverting through
        // a later full snapshot must update SQL even though it equals the
        // older, pre-patch snapshot that originally initialized the writer.
        storage.commit(original.clone()).unwrap();
        for account in [&first, &second] {
            let durable: serde_json::Value =
                sqlx::query_scalar("SELECT save_state FROM characters WHERE user_id=$1")
                    .bind(&account.user_id)
                    .fetch_one(pool)
                    .await
                    .unwrap();
            assert_eq!(
                durable, account.save,
                "later snapshot must use the post-patch baseline"
            );
        }
        sqlx::query(&format!("ALTER TABLE characters ADD CONSTRAINT game2_patch_rollback CHECK(user_id <> '{}' OR stones <> 876543219)", first_id.replace('\'', "''")))
            .execute(pool).await.unwrap();
        let mut rejected = with_phase(&first, "rollback-rejected");
        rejected.save["stones"] = json!(876543219);
        let sibling = with_phase(&second, "rollback-sibling");
        let gate_after = with_phase(&first, "gate-rollback");
        let results = queued_patch_wave(
            storage,
            pool,
            gate_after.clone(),
            vec![rejected.clone(), sibling.clone()],
        )
        .await;
        assert!(results[0].is_ok());
        for result in &results[1..] {
            let error = result.as_ref().unwrap_err();
            assert!(
                !error.published,
                "known SQL rollback must be reported to every grouped caller"
            );
        }
        assert_eq!(
            results[1].as_ref().unwrap_err().error,
            results[2].as_ref().unwrap_err().error
        );
        for account in [&gate_after, &second] {
            let durable: serde_json::Value =
                sqlx::query_scalar("SELECT save_state FROM characters WHERE user_id=$1")
                    .bind(&account.user_id)
                    .fetch_one(pool)
                    .await
                    .unwrap();
            assert_eq!(
                durable, account.save,
                "one rejected patch must roll back its whole group"
            );
        }
        let rejected_audits: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM game2_patch_audit WHERE phase LIKE 'rollback-%'",
        )
        .fetch_one(pool)
        .await
        .unwrap();
        assert_eq!(rejected_audits, 0);
        sqlx::query("ALTER TABLE characters DROP CONSTRAINT game2_patch_rollback")
            .execute(pool)
            .await
            .unwrap();
        storage
            .commit_accounts(vec![rejected.clone(), sibling.clone()])
            .unwrap();
        for account in [&rejected, &sibling] {
            let durable: serde_json::Value =
                sqlx::query_scalar("SELECT save_state FROM characters WHERE user_id=$1")
                    .bind(&account.user_id)
                    .fetch_one(pool)
                    .await
                    .unwrap();
            assert_eq!(
                durable, account.save,
                "rollback must leave a retryable patch"
            );
        }
        assert!(
            !storage
                .commit_accounts(vec![first.clone(), first.clone()])
                .unwrap_err()
                .published
        );
        let mut unknown = first.clone();
        unknown.user_id = "unknown-patch-account".into();
        assert!(
            !storage
                .commit_accounts(vec![unknown])
                .unwrap_err()
                .published
        );
        storage.commit(original).unwrap();
        sqlx::raw_sql("DROP TRIGGER game2_patch_record ON characters;DROP FUNCTION game2_patch_record();DROP TABLE game2_patch_audit;")
            .execute(pool).await.unwrap();
        eprintln!("PostgreSQL account patches: adjacent disjoint calls share one COMMIT; conflicts remain ordered; every caller receives group rollback; retry, mirror refresh, full-snapshot reversion and unrelated rows survive");
    }

    async fn real_postgres_appstate_patch_publication_barrier(
        state: &Arc<AppState>,
        pool: &PgPool,
        first_id: &str,
        preferred_second_id: &str,
    ) {
        fn stripe(id: &str) -> usize {
            use std::hash::{Hash, Hasher};
            let mut hasher = std::collections::hash_map::DefaultHasher::new();
            id.hash(&mut hasher);
            hasher.finish() as usize % 256
        }
        fn receive<T>(receiver: &mpsc::Receiver<T>) -> T {
            crate::persistence_gate::blocking(|| {
                receiver.recv_timeout(std::time::Duration::from_secs(15))
            })
            .expect("controlled AppState transaction must reach its next barrier")
        }
        let first = state.accounts.get(first_id).unwrap().value().clone();
        // Separate stripes exercise concurrent reservations. Separate DashMap
        // shards let the test block one cache publication independently of the
        // other, without adding production hooks or changing transaction APIs.
        let second = (0..1024)
            .find_map(|attempt| {
                let mut candidates: Vec<_> =
                    state.accounts.iter().map(|a| a.value().clone()).collect();
                candidates.sort_by_key(|a| a.user_id != preferred_second_id);
                let first_guard = state.accounts.get(first_id).unwrap();
                let selected = candidates.into_iter().find(|candidate| {
                    if candidate.user_id == first_id
                        || stripe(&candidate.user_id) == stripe(first_id)
                    {
                        return false;
                    }
                    matches!(
                        state.accounts.try_get_mut(&candidate.user_id),
                        dashmap::try_result::TryResult::Present(_)
                    )
                });
                drop(first_guard);
                if selected.is_some() {
                    return selected;
                }
                // The integration database is disposable. An extra test account
                // avoids relying on random existing UUIDs landing in distinct shards.
                state.create_or_get_guest(
                    &format!("appstate-publication-{attempt}"),
                    &Default::default(),
                );
                None
            })
            .expect("fixture must provide two distinct account stripes and cache shards");
        state.try_save_accounts().unwrap();
        let make_player = |account: &AccountRecord| {
            let mut player = test_support::player(state);
            player.id = account.user_id.clone();
            player.user_id = account.user_id.clone();
            player.map_id = account.map_id.clone();
            player.khu = account.khu;
            player.x = account.x;
            player.y = account.y;
            player.dir = account.dir;
            player.appearance = account.appearance.clone();
            player.save = account.save.clone();
            player
        };
        let writer_pid: i32 = sqlx::query_scalar("SELECT pid FROM pg_locks WHERE locktype='advisory' AND granted AND objsubid=1 AND ((classid::bigint << 32) | objid::bigint)=826438219776")
            .fetch_one(pool).await.unwrap();
        let mut sql_gate = pool.begin().await.unwrap();
        sqlx::query("LOCK TABLE game_state_commit_marker IN ACCESS EXCLUSIVE MODE")
            .execute(&mut *sql_gate)
            .await
            .unwrap();
        let (entered_tx, entered_rx) = mpsc::channel();
        let (finished_tx, finished_rx) = mpsc::channel();
        let mut releases = Vec::new();
        let mut transactions = Vec::new();
        for (index, account) in [&first, &second].into_iter().enumerate() {
            let state = state.clone();
            let entered = entered_tx.clone();
            let finished = finished_tx.clone();
            let (release, proceed) = mpsc::channel();
            releases.push(release);
            let mut players = vec![make_player(account)];
            transactions.push(std::thread::spawn(move || {
                state
                    .transact_players_state(&mut players, |players| {
                        players[0].save["flags"]["appStatePublicationProbe"] = json!(index + 1);
                        entered.send(index).unwrap();
                        receive(&proceed);
                        (json!({"ok":true}), true)
                    })
                    .unwrap();
                finished.send(index).unwrap();
                players.remove(0)
            }));
        }
        let mut entered = vec![receive(&entered_rx), receive(&entered_rx)];
        entered.sort_unstable();
        assert_eq!(
            entered,
            vec![0, 1],
            "both disjoint AppState mutations must enter before SQL resumes"
        );
        let first_publication = state.accounts.get(first_id).unwrap();
        let second_publication = state.accounts.get(&second.user_id).unwrap();
        let (legacy_attempt_tx, legacy_attempt_rx) = mpsc::channel();
        let (legacy_entered_tx, legacy_entered_rx) = mpsc::channel();
        let legacy_state = state.clone();
        let legacy_first_id = first_id.to_owned();
        let legacy_second_id = second.user_id.clone();
        let rotated_token = format!("appstate-barrier-{}", uuid::Uuid::new_v4());
        let expected_token = rotated_token.clone();
        let legacy = std::thread::spawn(move || {
            legacy_attempt_tx.send(()).unwrap();
            legacy_state
                .update_account_durable(&legacy_first_id, |account| {
                    legacy_entered_tx.send(()).unwrap();
                    assert_eq!(
                        account.save["flags"]["appStatePublicationProbe"], 1,
                        "credential writer must see the first canonical publication"
                    );
                    assert_eq!(
                        legacy_state.accounts.get(&legacy_second_id).unwrap().save["flags"]
                            ["appStatePublicationProbe"],
                        2,
                        "credential writer must see the second canonical publication"
                    );
                    account.token = rotated_token;
                    Ok(())
                })
                .unwrap();
        });
        receive(&legacy_attempt_rx);
        for release in releases {
            release.send(()).unwrap();
        }
        let deadline = tokio::time::Instant::now() + std::time::Duration::from_secs(5);
        loop {
            let waiting: bool = sqlx::query_scalar("SELECT EXISTS(SELECT 1 FROM pg_stat_activity WHERE pid=$1 AND wait_event_type='Lock')")
                .bind(writer_pid).fetch_one(pool).await.unwrap();
            if waiting {
                break;
            }
            assert!(
                tokio::time::Instant::now() < deadline,
                "AppState patch must reach the controlled SQL lock"
            );
            tokio::task::yield_now().await;
        }
        assert!(
            legacy_entered_rx.try_recv().is_err(),
            "legacy writer must wait while SQL acknowledgement is paused"
        );
        assert!(
            finished_rx.try_recv().is_err(),
            "no AppState transaction may return before SQL commits"
        );
        sql_gate.commit().await.unwrap();
        let deadline = tokio::time::Instant::now() + std::time::Duration::from_secs(5);
        loop {
            let durable: Vec<(String, serde_json::Value)> = sqlx::query_as("SELECT user_id,COALESCE(save_state->'flags'->'appStatePublicationProbe','null'::jsonb) FROM characters WHERE user_id=ANY($1::text[])")
                .bind(vec![first_id, second.user_id.as_str()]).fetch_all(pool).await.unwrap();
            if durable.len() == 2
                && durable
                    .iter()
                    .all(|(id, value)| value.as_u64() == Some(if id == first_id { 1 } else { 2 }))
            {
                break;
            }
            assert!(
                tokio::time::Instant::now() < deadline,
                "both SQL patches must commit while canonical publication is held"
            );
            tokio::task::yield_now().await;
        }
        assert_eq!(first_publication.save, first.save);
        assert_eq!(second_publication.save, second.save);
        assert!(
            legacy_entered_rx.try_recv().is_err(),
            "SQL success alone must not release the legacy snapshot barrier"
        );
        drop(first_publication);
        assert_eq!(
            receive(&finished_rx),
            0,
            "first patch can finish while the second cache publication remains held"
        );
        assert!(
            legacy_entered_rx.try_recv().is_err(),
            "one published account must not release the other account reservation"
        );
        assert_eq!(second_publication.save, second.save);
        drop(second_publication);
        assert_eq!(receive(&finished_rx), 1);
        receive(&legacy_entered_rx);
        let expected: Vec<_> = transactions
            .into_iter()
            .map(|transaction| crate::persistence_gate::blocking(|| transaction.join()).unwrap())
            .collect();
        crate::persistence_gate::blocking(|| legacy.join()).unwrap();
        state.try_save_accounts().unwrap();
        for player in expected {
            let cached = state.accounts.get(&player.user_id).unwrap().value().clone();
            let (save, token, password): (serde_json::Value, String, String) = sqlx::query_as("SELECT c.save_state,a.token,a.password_hash FROM characters c JOIN accounts a USING(user_id) WHERE c.user_id=$1")
                .bind(&player.user_id).fetch_one(pool).await.unwrap();
            assert_eq!(cached.save, player.persisted_save());
            assert_eq!(
                save, cached.save,
                "SQL and cache must agree after patches and the legacy full snapshot"
            );
            assert_eq!(token, cached.token);
            assert_eq!(password, cached.password_hash);
        }
        assert_eq!(state.accounts.get(first_id).unwrap().token, expected_token);
        assert_eq!(
            state.accounts.get(first_id).unwrap().password_hash,
            first.password_hash
        );
        assert_eq!(
            state.accounts.get(&second.user_id).unwrap().token,
            second.token
        );
        // Restore the surrounding integration fixture, including token indexes.
        for original in [first, second] {
            let id = original.user_id.clone();
            state
                .update_account_durable(&id, |account| {
                    *account = original;
                    Ok(())
                })
                .unwrap();
        }
        eprintln!("PostgreSQL AppState concurrency: two disjoint parties commit under paused SQL; legacy credential/full-snapshot writer waits through both acknowledgements AND both canonical publications; DB/cache/progression/token/password remain equal");
    }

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
    async fn real_postgres_weekly_closed_standings_survive_deletion_restart_and_sql_rollbacks() {
        use crate::state::OnlinePlayer;

        fn competitor(
            state: &Arc<AppState>,
            name: &str,
            target: i64,
            weight: u64,
            now: i64,
        ) -> OnlinePlayer {
            let account = state.create_or_get_guest(name, &Default::default());
            let mut player = test_support::player(state);
            player.id = account.user_id.clone();
            player.user_id = account.user_id;
            player.map_id = "duoc_vien".into();
            player.save["bag"] = json!({});
            player.save["bound"] = json!({});
            player.save["stones"] = json!(0);
            player.save["flags"]["svVcStats"] = json!({"week":target,
                "tuan":{"ca":"ngan_tuyen","can":weight,"at":now-604_800_000}});
            state
                .transact_player_state(&mut player, |_| (json!({"ok":true}), true))
                .unwrap();
            player
        }

        async fn settle(state: &AppState, player: OnlinePlayer, now: i64) -> OnlinePlayer {
            let room = state.get_or_create_room("duoc_vien", 1);
            let mut room = room.write().await;
            let id = player.id.clone();
            room.players.insert(id.clone(), player);
            crate::systems::inventory::tick_fishing(state, &mut room, now);
            room.players.remove(&id).unwrap()
        }

        fn restore(state: &Arc<AppState>, previous: &OnlinePlayer) -> OnlinePlayer {
            let account = state.accounts.get(&previous.user_id).unwrap();
            let mut player = previous.clone();
            player.save = account.save.clone();
            player.appearance = account.appearance.clone();
            player
        }

        async fn restart(mut previous: Arc<AppState>, pool: &PgPool) -> Arc<AppState> {
            // Reload BOTH normalized accounts and the durable global ledger.
            // Carry only the writer's lifetime lock across the simulated restart.
            let documents = crate::database::load_runtime_documents(pool).await.unwrap();
            let storage = Arc::get_mut(&mut previous).unwrap().postgres_storage.take();
            let restored = AppState::new_with_runtime_documents_and_storage(
                previous.base_dir.clone(),
                Some(pool.clone()),
                documents,
                storage,
            )
            .unwrap();
            crate::database::load_all_from_postgres(&restored, pool)
                .await
                .unwrap();
            restored
        }

        async fn saved(pool: &PgPool, id: &str) -> serde_json::Value {
            sqlx::query_scalar("SELECT save_state FROM characters WHERE user_id=$1")
                .bind(id)
                .fetch_one(pool)
                .await
                .unwrap()
        }

        fn assert_second(player: &OnlinePlayer, target: i64) {
            assert_eq!(player.save["stones"], 2000);
            assert_eq!(
                player.save["flags"]["svVcWeeklyPaid"][target.to_string()]["rank"],
                2
            );
            assert_eq!(player.save["bag"]["ngu_lan"], 45);
            assert!(player.save["bag"]["con_bang_giap"].is_null());
        }

        let Ok(url) = std::env::var("GAME2_TEST_DATABASE_URL") else {
            eprintln!(
                "Set GAME2_TEST_DATABASE_URL to run the isolated PostgreSQL weekly regression"
            );
            return;
        };
        let pool = crate::database::connect_postgres_pool(&url).await.unwrap();
        let schema: Option<String> = sqlx::query_scalar("SELECT to_regnamespace('pixel')::text")
            .fetch_one(&pool)
            .await
            .unwrap();
        assert!(
            schema.is_none(),
            "weekly regression requires its own fresh disposable database"
        );
        let storage = PostgresStorage::start(&pool).unwrap();
        let mut state = test_support::state();
        let mutable = Arc::get_mut(&mut state).unwrap();
        mutable.postgres_storage = Some(storage);
        mutable.db_pool = Some(pool.clone());
        let now = AppState::now_ms();
        let old =
            (now + 25_200_000 - (3 * 86_400_000 + 23 * 3_600_000)).div_euclid(604_800_000) - 1;
        let first = competitor(&state, "weekly-sql-first", old, 20_000, now);
        let second = competitor(&state, "weekly-sql-second", old, 19_000, now);

        // The global freeze may commit independently; it must never contain a
        // delivery receipt. A rejected account reward remains fully retryable.
        sqlx::query(&format!("ALTER TABLE characters ADD CONSTRAINT weekly_reject_reward CHECK(user_id <> '{}' OR NOT COALESCE((save_state->'flags'->'svVcWeeklyPaid') ? '{old}', false))", first.user_id))
            .execute(&pool).await.unwrap();
        let mut first = settle(&state, first, now).await;
        assert_eq!(first.save["stones"], 0);
        assert!(first.save["flags"]["svVcWeeklyPaid"][old.to_string()].is_null());
        assert_eq!(saved(&pool, &first.user_id).await, first.persisted_save());
        let frozen = crate::database::load_runtime_document(&pool, "van_can_weekly")
            .await
            .unwrap()
            .unwrap();
        assert_eq!(
            frozen["weeks"][old.to_string()][0]["user_id"],
            first.user_id
        );
        assert!(frozen["weeks"][old.to_string()][0].get("paid").is_none());
        sqlx::query("ALTER TABLE characters DROP CONSTRAINT weekly_reject_reward")
            .execute(&pool)
            .await
            .unwrap();
        first = settle(&state, first, now + 1).await;
        assert_eq!(first.save["stones"], 3000);
        assert_eq!(first.save["bag"]["con_bang_giap"], 1);
        assert_eq!(saved(&pool, &first.user_id).await, first.persisted_save());
        let account = state.accounts.get(&first.user_id).unwrap().value().clone();
        state.delete_verified_account_durable(&account).unwrap();
        let remaining: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM accounts WHERE user_id=$1")
            .bind(&first.user_id)
            .fetch_one(&pool)
            .await
            .unwrap();
        assert_eq!(remaining, 0);
        state = restart(state, &pool).await;
        let second = settle(&state, restore(&state, &second), now + 2).await;
        assert_second(&second, old);
        assert_eq!(saved(&pool, &second.user_id).await, second.persisted_save());
        state = restart(state, &pool).await;
        let second = settle(&state, restore(&state, &second), now + 3).await;
        assert_second(&second, old);

        // Deletion before ANY claim must freeze the old table in its very same
        // SQL transaction. Rejecting that document must also reject deletion.
        let earlier = old - 1;
        let third = competitor(&state, "weekly-sql-delete-first", earlier, 30_000, now);
        let fourth = competitor(&state, "weekly-sql-delete-second", earlier, 29_000, now);
        let before = crate::database::load_runtime_document(&pool, "van_can_weekly")
            .await
            .unwrap()
            .unwrap();
        sqlx::query(&format!("ALTER TABLE runtime_documents ADD CONSTRAINT weekly_reject_deletion CHECK(document_key <> 'van_can_weekly' OR NOT COALESCE((document_value->'weeks') ? '{earlier}', false))"))
            .execute(&pool).await.unwrap();
        let account = state.accounts.get(&third.user_id).unwrap().value().clone();
        assert!(state.delete_verified_account_durable(&account).is_err());
        assert!(state.accounts.contains_key(&third.user_id));
        assert_eq!(saved(&pool, &third.user_id).await, third.persisted_save());
        let remaining: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM accounts WHERE user_id=$1")
            .bind(&third.user_id)
            .fetch_one(&pool)
            .await
            .unwrap();
        assert_eq!(remaining, 1);
        assert_eq!(
            state.runtime_document("van_can_weekly"),
            Some(before.clone())
        );
        assert_eq!(
            crate::database::load_runtime_document(&pool, "van_can_weekly")
                .await
                .unwrap(),
            Some(before)
        );
        sqlx::query("ALTER TABLE runtime_documents DROP CONSTRAINT weekly_reject_deletion")
            .execute(&pool)
            .await
            .unwrap();
        state.delete_verified_account_durable(&account).unwrap();
        state = restart(state, &pool).await;
        assert!(!state.accounts.contains_key(&third.user_id));
        let fourth = settle(&state, restore(&state, &fourth), now + 4).await;
        assert_second(&fourth, earlier);
        assert_eq!(saved(&pool, &fourth.user_id).await, fourth.persisted_save());
        state = restart(state, &pool).await;
        let fourth = settle(&state, restore(&state, &fourth), now + 5).await;
        assert_second(&fourth, earlier);
        eprintln!("PostgreSQL weekly regression: SQL reward rejection rolls back delivery; immutable placements survive first-place deletion and database reload; deletion/document SQL rejection is atomic; retries and restarts never duplicate prizes");
    }

    async fn waiting_bootstrap_pid(pool: &PgPool) -> i32 {
        let deadline = tokio::time::Instant::now() + std::time::Duration::from_secs(5);
        loop {
            let pid: Option<i32> = sqlx::query_scalar("SELECT owner.pid FROM pg_locks owner JOIN pg_locks migration ON migration.pid=owner.pid
                WHERE owner.locktype='advisory' AND owner.granted AND owner.objsubid=1
                AND ((owner.classid::bigint << 32)|owner.objid::bigint)=826438219776
                AND migration.locktype='advisory' AND NOT migration.granted AND migration.objsubid=1
                AND ((migration.classid::bigint << 32)|migration.objid::bigint)=826438219777")
                .fetch_optional(pool).await.unwrap();
            if let Some(pid) = pid {
                return pid;
            }
            assert!(
                tokio::time::Instant::now() < deadline,
                "writer must hold its lifetime lock before waiting for bootstrap migration"
            );
            tokio::time::sleep(std::time::Duration::from_millis(20)).await;
        }
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn real_postgres_commits_escrow_receipts_deletion_and_rolls_back_sql_failure() {
        let Ok(url) = std::env::var("GAME2_TEST_DATABASE_URL") else {
            eprintln!(
                "Set GAME2_TEST_DATABASE_URL to run the isolated PostgreSQL integration test"
            );
            return;
        };
        let pool = crate::database::connect_postgres_pool(&url).await.unwrap();
        let schema: Option<String> = sqlx::query_scalar("SELECT to_regnamespace('pixel')::text")
            .fetch_one(&pool)
            .await
            .unwrap();
        assert!(schema.is_none(),"this integration test requires a fresh disposable database; connecting alone must not bootstrap it");
        let mut bootstrap_gate = pool.acquire().await.unwrap();
        sqlx::query("SELECT pg_advisory_lock(826438219777)")
            .execute(&mut *bootstrap_gate)
            .await
            .unwrap();
        let first_pool = pool.clone();
        let interrupted_start =
            tokio::task::spawn_blocking(move || PostgresStorage::start(&first_pool));
        let interrupted_pid = waiting_bootstrap_pid(&pool).await;
        let duplicate = PostgresStorage::start(&pool)
            .err()
            .expect("duplicate startup must fail before entering bootstrap");
        assert!(duplicate.to_string().contains("Another Pixel server already owns this database"),"duplicate must refuse the lifetime lock before reaching the blocked migration: {duplicate}");
        let schema: Option<String> = sqlx::query_scalar("SELECT to_regnamespace('pixel')::text")
            .fetch_one(&pool)
            .await
            .unwrap();
        assert!(
            schema.is_none(),
            "blocked/duplicate startup must not have run any schema or seed write"
        );
        let terminated: bool = sqlx::query_scalar("SELECT pg_terminate_backend($1)")
            .bind(interrupted_pid)
            .fetch_one(&pool)
            .await
            .unwrap();
        assert!(terminated);
        let interrupted =
            tokio::time::timeout(std::time::Duration::from_secs(5), interrupted_start)
                .await
                .expect("bootstrap must abort when its own lifetime-lock session is lost")
                .unwrap();
        assert!(interrupted.is_err());
        let successor_pool = pool.clone();
        let successor_start =
            tokio::task::spawn_blocking(move || PostgresStorage::start(&successor_pool));
        let successor_pid = waiting_bootstrap_pid(&pool).await;
        assert_ne!(successor_pid, interrupted_pid);
        let waiting_migrations:i64=sqlx::query_scalar("SELECT COUNT(*) FROM pg_locks WHERE locktype='advisory' AND NOT granted AND objsubid=1 AND ((classid::bigint << 32)|objid::bigint)=826438219777")
            .fetch_one(&pool).await.unwrap();
        assert_eq!(
            waiting_migrations, 1,
            "lost bootstrap must not leave a pooled migration running beside the successor"
        );
        let unlocked: bool = sqlx::query_scalar("SELECT pg_advisory_unlock(826438219777)")
            .fetch_one(&mut *bootstrap_gate)
            .await
            .unwrap();
        assert!(unlocked);
        drop(bootstrap_gate);
        let initial_storage =
            tokio::time::timeout(std::time::Duration::from_secs(20), successor_start)
                .await
                .unwrap()
                .unwrap()
                .unwrap();
        initial_storage.recover().unwrap();
        assert!(!initial_storage.authority_lost());
        let item_count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM items_catalog")
            .fetch_one(&pool)
            .await
            .unwrap();
        assert!(item_count > 0, "static catalog seed must be durable");
        eprintln!("PostgreSQL startup: plain pool performs no bootstrap; duplicate refuses before migration; terminated bootstrap cannot outlive its writer; successor seeds on its own locked session");

        let mut state = test_support::state();
        let account = state.create_or_get_guest("sql-owner", &Default::default());
        let mut player = test_support::player(&state);
        player.id = account.user_id.clone();
        player.user_id = account.user_id.clone();
        player.save["bag"] = json!({"linh_ngu":5});
        player.save["stones"] = json!(500);
        let mutable = Arc::get_mut(&mut state).unwrap();
        mutable.postgres_storage = Some(initial_storage);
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
        state
            .transact_player_document_state(&mut player, atomic_key, &atomic_document, |p| {
                p.save["flags"]["sqlLedgerOnce"] = json!(true);
                (json!({"ok":true}), true)
            })
            .unwrap();
        assert_eq!(
            crate::database::load_runtime_document(&pool, atomic_key)
                .await
                .unwrap(),
            Some(atomic_document.clone())
        );
        let saved: serde_json::Value =
            sqlx::query_scalar("SELECT save_state FROM characters WHERE user_id=$1")
                .bind(&player.user_id)
                .fetch_one(&pool)
                .await
                .unwrap();
        assert_eq!(saved["flags"]["sqlLedgerOnce"], true);
        sqlx::query("ALTER TABLE runtime_documents ADD CONSTRAINT completion_document CHECK(document_key <> 'atomic-integration-ledger' OR document_value->>'status' <> 'reject')")
            .execute(&pool).await.unwrap();
        let before_atomic = player.persisted_save();
        assert!(state
            .transact_player_document_state(
                &mut player,
                atomic_key,
                &json!({"status":"reject"}),
                |p| {
                    p.save["stones"] = json!(0);
                    p.save["flags"]["sqlLedgerOnce"] = json!(false);
                    (json!({"ok":true}), true)
                }
            )
            .is_err());
        assert_eq!(player.persisted_save(), before_atomic);
        assert_eq!(
            state.runtime_document(atomic_key),
            Some(atomic_document.clone())
        );
        assert_eq!(
            crate::database::load_runtime_document(&pool, atomic_key)
                .await
                .unwrap(),
            Some(atomic_document)
        );
        let saved: serde_json::Value =
            sqlx::query_scalar("SELECT save_state FROM characters WHERE user_id=$1")
                .bind(&player.user_id)
                .fetch_one(&pool)
                .await
                .unwrap();
        assert_eq!(saved, before_atomic);
        sqlx::query("ALTER TABLE runtime_documents DROP CONSTRAINT completion_document")
            .execute(&pool)
            .await
            .unwrap();
        // Ordinary market request IDs use "cho_" plus a 64-character SHA-256
        // digest. Exercise the production handler against PostgreSQL so its
        // 68-character listing IDs cannot silently outgrow the SQL schema.
        let plain_request = json!({"itemId":"linh_ngu","qty":1,"price":20,
            "requestId":"sql-plain-market-receipt","requestSeq":1});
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
        let cancel_request =
            json!({"listingId":plain_id,"requestId":"sql-plain-market-cancel","requestSeq":2});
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
        let consumed: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM market_listings WHERE id=$1")
            .bind(plain_id)
            .fetch_one(&pool)
            .await
            .unwrap();
        assert_eq!(
            consumed, 0,
            "consumed rows are pruned with the durable sequence receipt"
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

        let protected_id = bidders[0].user_id.clone();
        state.market.insert(
            "sql-delta-untouched-market".into(),
            MarketListing {
                id: "sql-delta-untouched-market".into(),
                seller_id: protected_id.clone(),
                seller_name: "Unchanged".into(),
                item_id: "linh_ngu".into(),
                qty: 1,
                price: 10,
                created_at: AppState::now_ms(),
                sold: false,
                claimed: false,
                auction: None,
            },
        );
        state.sects.insert(
            "sql-delta-untouched-sect".into(),
            SectRecord {
                id: "sql-delta-untouched-sect".into(),
                ten: "SQL delta untouched".into(),
                phe: "chinh".into(),
                chu_id: protected_id.clone(),
                chu_ten: "Unchanged".into(),
                cap: 1,
                quy: 0,
                thong_bao: String::new(),
                co: json!({}),
                thanh_vien: Vec::new(),
                don_xin: Vec::new(),
            },
        );
        state.try_save_accounts().unwrap();
        let unchanged_before: (String, String, String, String) = (
            sqlx::query_scalar("SELECT xmin::text FROM accounts WHERE user_id=$1")
                .bind(&protected_id)
                .fetch_one(&pool)
                .await
                .unwrap(),
            sqlx::query_scalar("SELECT xmin::text FROM characters WHERE user_id=$1")
                .bind(&protected_id)
                .fetch_one(&pool)
                .await
                .unwrap(),
            sqlx::query_scalar(
                "SELECT xmin::text FROM market_listings WHERE id='sql-delta-untouched-market'",
            )
            .fetch_one(&pool)
            .await
            .unwrap(),
            sqlx::query_scalar("SELECT xmin::text FROM sects WHERE id='sql-delta-untouched-sect'")
                .fetch_one(&pool)
                .await
                .unwrap(),
        );
        sqlx::raw_sql("CREATE FUNCTION game2_delta_guard() RETURNS trigger LANGUAGE plpgsql AS $$ BEGIN IF TG_NARGS=0 OR to_jsonb(OLD)->>TG_ARGV[0]=TG_ARGV[1] THEN RAISE EXCEPTION 'Unchanged row was rewritten'; END IF; IF TG_OP='DELETE' THEN RETURN OLD; END IF; RETURN NEW; END $$;
            CREATE TRIGGER game2_delta_accounts BEFORE UPDATE OR DELETE ON accounts FOR EACH ROW EXECUTE FUNCTION game2_delta_guard();
            CREATE TRIGGER game2_delta_market BEFORE UPDATE OR DELETE ON market_listings FOR EACH ROW EXECUTE FUNCTION game2_delta_guard();
            CREATE TRIGGER game2_delta_sects BEFORE UPDATE OR DELETE ON sects FOR EACH ROW EXECUTE FUNCTION game2_delta_guard();")
            .execute(&pool).await.unwrap();
        sqlx::query(&format!("CREATE TRIGGER game2_delta_characters BEFORE UPDATE OR DELETE ON characters FOR EACH ROW EXECUTE FUNCTION game2_delta_guard('user_id','{}')",protected_id.replace('\'',"''")))
            .execute(&pool).await.unwrap();
        {
            let mut room = survey_room.write().await;
            let player = room.players.get_mut(&account.user_id).unwrap();
            state
                .transact_player_state(player, |p| {
                    let stones = p.save["stones"].as_i64().unwrap_or(0);
                    p.save["stones"] = json!(stones + 7);
                    (json!({"ok":true}), true)
                })
                .unwrap();
            state
                .transact_players_state(std::slice::from_mut(player), |players| {
                    players[0].save["flags"]["sqlPartyOnline"] = json!(true);
                    (json!({"ok":true}), true)
                })
                .unwrap();
        }
        state.try_save_accounts().unwrap();
        let unchanged_after: (String, String, String, String) = (
            sqlx::query_scalar("SELECT xmin::text FROM accounts WHERE user_id=$1")
                .bind(&protected_id)
                .fetch_one(&pool)
                .await
                .unwrap(),
            sqlx::query_scalar("SELECT xmin::text FROM characters WHERE user_id=$1")
                .bind(&protected_id)
                .fetch_one(&pool)
                .await
                .unwrap(),
            sqlx::query_scalar(
                "SELECT xmin::text FROM market_listings WHERE id='sql-delta-untouched-market'",
            )
            .fetch_one(&pool)
            .await
            .unwrap(),
            sqlx::query_scalar("SELECT xmin::text FROM sects WHERE id='sql-delta-untouched-sect'")
                .fetch_one(&pool)
                .await
                .unwrap(),
        );
        assert_eq!(
            unchanged_after, unchanged_before,
            "wallet commit/no-op checkpoint must not rewrite unrelated rows"
        );
        sqlx::query(&format!("ALTER TABLE characters ADD CONSTRAINT game2_delta_rollback CHECK(user_id <> '{}' OR stones <> 999999999)",account.user_id.replace('\'',"''")))
            .execute(&pool).await.unwrap();
        {
            let mut room = survey_room.write().await;
            let player = room.players.get_mut(&account.user_id).unwrap();
            let before = player.persisted_save();
            assert!(state
                .transact_player_state(player, |p| {
                    p.save["stones"] = json!(999999999);
                    (json!({"ok":true}), true)
                })
                .is_err());
            assert_eq!(player.persisted_save(), before);
            assert!(state
                .transact_players_state(std::slice::from_mut(player), |players| {
                    players[0].save["stones"] = json!(999999999);
                    (json!({"ok":true}), true)
                })
                .is_err());
            assert_eq!(player.persisted_save(), before);
            sqlx::query("ALTER TABLE characters DROP CONSTRAINT game2_delta_rollback")
                .execute(&pool)
                .await
                .unwrap();
            state
                .transact_player_state(player, |p| {
                    p.save["stones"] = json!(999999999);
                    (json!({"ok":true}), true)
                })
                .unwrap();
        }
        let retried_stones: i64 =
            sqlx::query_scalar("SELECT stones FROM characters WHERE user_id=$1")
                .bind(&account.user_id)
                .fetch_one(&pool)
                .await
                .unwrap();
        assert_eq!(
            retried_stones, 999999999,
            "failed delta must not advance the last committed baseline"
        );
        sqlx::raw_sql("DROP TRIGGER game2_delta_accounts ON accounts;DROP TRIGGER game2_delta_characters ON characters;DROP TRIGGER game2_delta_market ON market_listings;DROP TRIGGER game2_delta_sects ON sects;DROP FUNCTION game2_delta_guard();")
            .execute(&pool).await.unwrap();
        {
            let mut room = survey_room.write().await;
            let player = room.players.get_mut(&account.user_id).unwrap();
            state
                .transact_players_accounts_state(std::slice::from_mut(player), |players, saves| {
                    players[0].save["flags"]["sqlPartyMixed"] = json!(true);
                    saves.get_mut(&protected_id).unwrap()["flags"]["sqlPartyMixed"] = json!(true);
                    (json!({"ok":true}), true)
                })
                .unwrap();
        }
        for user_id in [&account.user_id, &protected_id] {
            let durable: serde_json::Value =
                sqlx::query_scalar("SELECT save_state FROM characters WHERE user_id=$1")
                    .bind(user_id)
                    .fetch_one(&pool)
                    .await
                    .unwrap();
            assert_eq!(durable["flags"]["sqlPartyMixed"], true);
            assert_eq!(state.accounts.get(user_id).unwrap().save, durable);
        }
        // A battle result must not split its character rewards, offline claims,
        // guild treasury, and shared-instance receipt across SQL commits.
        {
            let mut room = survey_room.write().await;
            let player = room.players.get_mut(&account.user_id).unwrap();
            let before = player.persisted_save();
            let offline_before = state.accounts.get(&protected_id).unwrap().save.clone();
            let treasury_before = state.sects.get("sql-delta-untouched-sect").unwrap().quy;
            let document = json!({"id":"sql-combat-match","revision":1});
            sqlx::query("ALTER TABLE sects ADD CONSTRAINT game2_combat_rollback CHECK(id <> 'sql-delta-untouched-sect' OR treasury_stones <> 991337)")
                .execute(&pool).await.unwrap();
            for should_fail in [true, false] {
                let outcome = state.transact_combat_accounts_state(
                    std::slice::from_mut(player),
                    |players, saves, sects| {
                        players[0].save["flags"]["sqlCombatAtomic"] = json!(true);
                        saves.get_mut(&protected_id).unwrap()["flags"]["sqlCombatAtomic"] =
                            json!(true);
                        sects
                            .iter_mut()
                            .find(|s| s.id == "sql-delta-untouched-sect")
                            .unwrap()
                            .quy = 991337;
                        Ok(vec![("sql_combat_atomic".into(), document.clone())])
                    },
                );
                assert_eq!(outcome.is_err(), should_fail);
                if should_fail {
                    assert_eq!(player.persisted_save(), before);
                    assert_eq!(
                        state.accounts.get(&protected_id).unwrap().save,
                        offline_before
                    );
                    assert_eq!(
                        state.sects.get("sql-delta-untouched-sect").unwrap().quy,
                        treasury_before
                    );
                    assert!(state.runtime_document("sql_combat_atomic").is_none());
                    assert!(
                        crate::database::load_runtime_document(&pool, "sql_combat_atomic")
                            .await
                            .unwrap()
                            .is_none()
                    );
                    sqlx::query("ALTER TABLE sects DROP CONSTRAINT game2_combat_rollback")
                        .execute(&pool)
                        .await
                        .unwrap();
                }
            }
            for user in [&account.user_id, &protected_id] {
                let saved: serde_json::Value =
                    sqlx::query_scalar("SELECT save_state FROM characters WHERE user_id=$1")
                        .bind(user)
                        .fetch_one(&pool)
                        .await
                        .unwrap();
                assert_eq!(saved["flags"]["sqlCombatAtomic"], true);
            }
            let treasury: i64 = sqlx::query_scalar(
                "SELECT treasury_stones FROM sects WHERE id='sql-delta-untouched-sect'",
            )
            .fetch_one(&pool)
            .await
            .unwrap();
            assert_eq!(treasury, 991337);
            assert_eq!(
                crate::database::load_runtime_document(&pool, "sql_combat_atomic")
                    .await
                    .unwrap(),
                Some(document)
            );
            eprintln!("PostgreSQL combat: player/offline/guild/instance journal reject together, retry together, and publish only after SQL commit");
        }
        state.market.remove("sql-delta-untouched-market");
        state.sects.remove("sql-delta-untouched-sect");
        state.try_save_accounts().unwrap();
        let deleted:i64=sqlx::query_scalar("SELECT (SELECT COUNT(*) FROM market_listings WHERE id='sql-delta-untouched-market')+(SELECT COUNT(*) FROM sects WHERE id='sql-delta-untouched-sect')")
            .fetch_one(&pool).await.unwrap();
        assert_eq!(deleted, 0);
        eprintln!("PostgreSQL delta: unchanged account/character/market/sect xmin survives rejecting rewrite triggers; rollback retries and targeted deletes passed");

        real_postgres_account_patch_groups(&state, &pool, &account.user_id, &protected_id).await;
        real_postgres_appstate_patch_publication_barrier(
            &state,
            &pool,
            &account.user_id,
            &protected_id,
        )
        .await;

        // A dropped lifetime lock may be acquired by a replacement server.
        // The stale process must detect the lost original session, remain
        // fenced permanently, and never replay its old in-memory snapshot.
        let writer_pid: i32 = sqlx::query_scalar("SELECT pid FROM pg_locks WHERE locktype='advisory' AND granted AND objsubid=1 AND ((classid::bigint << 32) | objid::bigint)=826438219776")
            .fetch_one(&pool).await.unwrap();
        let terminated: bool = sqlx::query_scalar("SELECT pg_terminate_backend($1)")
            .bind(writer_pid)
            .fetch_one(&pool)
            .await
            .unwrap();
        assert!(terminated);
        let replacement = PostgresStorage::start(&pool).unwrap();
        let replacement_document = json!({"authority":"replacement","revision":2});
        replacement
            .put_document("writer-authority-probe", &replacement_document)
            .unwrap();
        let deadline = tokio::time::Instant::now() + std::time::Duration::from_secs(15);
        while !state.postgres_storage.as_ref().unwrap().authority_lost()
            && tokio::time::Instant::now() < deadline
        {
            tokio::time::sleep(std::time::Duration::from_millis(50)).await;
        }
        assert!(
            state.postgres_storage.as_ref().unwrap().authority_lost(),
            "idle writer must discover the lost authority session"
        );
        assert!(!state.transaction_storage_ready());
        assert!(state
            .save_runtime_document("writer-authority-probe", &json!({"authority":"stale"}))
            .is_err());
        assert!(state.try_save_accounts().is_err());
        let mut stale_party = vec![survey_room.read().await.players[&account.user_id].clone()];
        let mut party_closure_called = false;
        assert!(state
            .transact_players_state(&mut stale_party, |_| {
                party_closure_called = true;
                (json!({"ok":true,"cachedReceipt":true}), false)
            })
            .is_err());
        assert!(!party_closure_called);
        let mut closure_called = false;
        let mut stale_player = test_support::player(&state);
        assert!(state
            .transact_player_state(&mut stale_player, |_| {
                closure_called = true;
                (json!({"ok":true,"cachedReceipt":true}), false)
            })
            .is_err());
        assert!(
            !closure_called,
            "receipt/no-change success must not bypass a lost writer authority"
        );
        assert_eq!(
            crate::database::load_runtime_document(&pool, "writer-authority-probe")
                .await
                .unwrap(),
            Some(replacement_document)
        );
        replacement.recover().unwrap();
        assert!(!replacement.authority_lost());
        eprintln!("PostgreSQL authority: terminated idle writer stays fenced after takeover; stale snapshot, document and cached success are rejected");
    }

    use std::sync::Arc;
}
