//! A durable redo journal commits account balances with market escrow or sect
//! task rewards. Every writer resolves it before taking a newer snapshot.
use super::{
    atomic_write_json, atomic_write_json_outcome, sync_json_directory, AccountRecord, AppState,
    MarketListing, OnlinePlayer, SectRecord,
};
use anyhow::Context;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::path::Path;
use uuid::Uuid;

const JOURNAL_FILE: &str = "market_transaction.json";

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct MarketJournal {
    version: u32,
    id: String,
    accounts: Vec<AccountRecord>,
    market: Vec<MarketListing>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    sects: Option<Vec<SectRecord>>,
}

/// Caller holds account_save_lock, or is starting the server before loading
/// accounts/market. This changes disk only: newer live mutations must survive.
pub(super) fn recover(directory: &Path) -> anyhow::Result<()> {
    // Also complete a previous unlink whose directory fsync failed. Without
    // this ordering, an old journal could reappear after a newer snapshot.
    sync_json_directory(directory).context("Cannot synchronize market journal directory")?;
    let path = directory.join(JOURNAL_FILE);
    let raw = match std::fs::read_to_string(&path) {
        Ok(raw) => raw,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(()),
        Err(error) => return Err(error).context("Cannot read market transaction journal"),
    };
    let journal: MarketJournal = serde_json::from_str(&raw)
        .context("Invalid market transaction journal; refusing writes")?;
    anyhow::ensure!(
        journal.version == 1 && Uuid::parse_str(&journal.id).is_ok(),
        "Unsupported market transaction journal; refusing writes"
    );
    let accounts = serde_json::to_string_pretty(&journal.accounts)
        .context("Cannot serialize journal accounts")?;
    let market =
        serde_json::to_string_pretty(&journal.market).context("Cannot serialize journal market")?;
    atomic_write_json(&directory.join("accounts.json"), &accounts)
        .context("Cannot recover accounts.json from market journal")?;
    atomic_write_json(&directory.join("market.json"), &market)
        .context("Cannot recover market.json from market journal")?;
    if let Some(sects) = &journal.sects {
        atomic_write_json(
            &directory.join("sects.json"),
            &serde_json::to_string_pretty(sects).context("Cannot serialize journal sects")?,
        )
        .context("Cannot recover sects.json from transaction journal")?;
    }
    std::fs::remove_file(&path).context("Cannot remove completed market journal")?;
    sync_json_directory(directory).context("Cannot synchronize completed market journal")?;
    Ok(())
}

fn restore_market(state: &AppState, before: Vec<MarketListing>) {
    state.market.clear();
    for listing in before {
        state.market.insert(listing.id.clone(), listing);
    }
}

pub(super) fn commit_removal(
    state: &AppState,
    accounts: Vec<AccountRecord>,
    market: Vec<MarketListing>,
    sects: Vec<SectRecord>,
) -> Result<(), (bool, String)> {
    let raw = serde_json::to_string_pretty(&MarketJournal {
        version: 1,
        id: Uuid::new_v4().to_string(),
        accounts,
        market,
        sects: Some(sects),
    })
    .map_err(|e| (false, e.to_string()))?;
    if let Err(failure) = atomic_write_json_outcome(&state.data_dir.join(JOURNAL_FILE), &raw) {
        if !failure.published || sync_json_directory(&state.data_dir).is_err() {
            return Err((failure.published, failure.error.to_string()));
        }
    }
    if let Err(error) = recover(&state.data_dir) {
        tracing::error!(%error,"Account removal committed; snapshot recovery pending");
    }
    Ok(())
}

fn update_account_from_player(account: &mut AccountRecord, player: &OnlinePlayer) {
    // Credentials may rotate concurrently; never restore/replace the complete
    // account using a snapshot taken before the gameplay mutation.
    account.save = player.persisted_save();
    account.appearance = player.appearance.clone();
    account.map_id = player.map_id.clone();
    account.khu = player.khu;
    account.x = player.x;
    account.y = player.y;
    account.dir = player.dir;
}

/// Whether an account-only mutation has entered the redo log matters even
/// when its directory cannot yet be synchronized. Published changes must not
/// be refunded/repeated; callers publish canonical pending state instead.
#[derive(Debug)]
pub(crate) struct PlayerTransactionError {
    pub published: bool,
    error: anyhow::Error,
}

impl std::fmt::Display for PlayerTransactionError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::Display::fmt(&self.error, f)
    }
}

impl From<anyhow::Error> for PlayerTransactionError {
    fn from(error: anyhow::Error) -> Self {
        Self {
            published: false,
            error,
        }
    }
}

impl AppState {
    /// Commit a party's admission/reward as one snapshot. The caller owns the
    /// source room and publishes these player copies only after this returns.
    /// All players must be distinct authenticated accounts; the closure may
    /// only mutate this slice and must not send packets or acquire room locks.
    pub(crate) fn transact_players_state(
        &self,
        players: &mut [OnlinePlayer],
        mutate: impl FnOnce(&mut [OnlinePlayer]) -> (Value, bool),
    ) -> Result<Value, PlayerTransactionError> {
        if !self.transaction_storage_ready() {
            return Err(anyhow::anyhow!("PostgreSQL player transactions are disabled").into());
        }
        let _guard = self
            .account_save_lock
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        recover(&self.data_dir)?;
        let mut ids = std::collections::HashSet::new();
        if players.is_empty()
            || players
                .iter()
                .any(|p| !ids.insert(p.user_id.clone()) || !self.accounts.contains_key(&p.user_id))
        {
            return Err(anyhow::anyhow!("Party contains missing or duplicate accounts").into());
        }
        let before = players.to_vec();
        let (result, changed) = mutate(players);
        if !changed || result.get("ok").and_then(Value::as_bool) != Some(true) {
            players.clone_from_slice(&before);
            return Ok(result);
        }
        // Identity belongs to the authenticated transport, never to gameplay.
        if players
            .iter()
            .zip(&before)
            .any(|(p, old)| p.user_id != old.user_id || p.id != old.id)
        {
            players.clone_from_slice(&before);
            return Err(anyhow::anyhow!("Party transaction changed player identity").into());
        }
        let mut accounts: Vec<AccountRecord> =
            self.accounts.iter().map(|a| a.value().clone()).collect();
        for player in players.iter() {
            let Some(account) = accounts.iter_mut().find(|a| a.user_id == player.user_id) else {
                players.clone_from_slice(&before);
                return Err(anyhow::anyhow!("Party account disappeared before commit").into());
            };
            update_account_from_player(account, player);
        }
        let journal = MarketJournal {
            version: 1,
            id: Uuid::new_v4().to_string(),
            accounts,
            market: self.market.iter().map(|a| a.value().clone()).collect(),
            sects: None,
        };
        let write = if self.postgres_storage.is_some() {
            self.commit_database_snapshot(journal.accounts, Some(journal.market), None)
        } else {
            let raw = match serde_json::to_string_pretty(&journal) {
                Ok(raw) => raw,
                Err(error) => {
                    players.clone_from_slice(&before);
                    return Err(anyhow::Error::from(error).into());
                }
            };
            atomic_write_json_outcome(&self.data_dir.join(JOURNAL_FILE), &raw)
        };
        if let Err(failure) = &write {
            if !failure.published {
                players.clone_from_slice(&before);
                return Err(
                    anyhow::anyhow!("Party transaction not committed: {}", failure.error).into(),
                );
            }
        }
        for player in players.iter() {
            if let Some(mut account) = self.accounts.get_mut(&player.user_id) {
                update_account_from_player(&mut account, player);
            }
        }
        if let Err(failure) = write {
            if self.postgres_storage.is_some() {
                return Err(PlayerTransactionError {
                    published: true,
                    error: anyhow::anyhow!(failure.error),
                });
            }
            if let Err(error) = sync_json_directory(&self.data_dir) {
                return Err(PlayerTransactionError {
                    published: true,
                    error: anyhow::anyhow!(
                        "Party transaction published; durability pending: {}; {}",
                        failure.error,
                        error
                    ),
                });
            }
        }
        if let Err(error) = recover(&self.data_dir) {
            tracing::error!(%error, "Party transaction committed; snapshot recovery pending");
        }
        Ok(result)
    }

    /// A single-account reward needs only one atomic snapshot. Unlike market
    /// transactions it changes no escrow and can keep the PostgreSQL mirror.
    /// The caller holds the player's room lock; the closure must not send.
    pub(crate) fn transact_player_account(
        &self,
        player: &mut OnlinePlayer,
        mutate: impl FnOnce(&mut OnlinePlayer) -> (Value, bool),
    ) -> Result<Value, PlayerTransactionError> {
        let _guard = self
            .account_save_lock
            .lock()
            .unwrap_or_else(|error| error.into_inner());
        recover(&self.data_dir)?;
        let before = player.clone();
        let (result, changed) = mutate(player);
        if !changed || result.get("ok").and_then(Value::as_bool) != Some(true) {
            *player = before;
            return Ok(result);
        }
        let prepared = (|| {
            let mut accounts: Vec<AccountRecord> =
                self.accounts.iter().map(|a| a.value().clone()).collect();
            let account = accounts
                .iter_mut()
                .find(|a| a.user_id == player.user_id)
                .context("Cannot commit reward without an authenticated account")?;
            update_account_from_player(account, player);
            let raw = serde_json::to_string_pretty(&accounts)
                .context("Cannot serialize account reward")?;
            Ok::<_, anyhow::Error>((accounts, raw))
        })();
        let (accounts, raw) = match prepared {
            Ok(prepared) => prepared,
            Err(error) => {
                *player = before;
                return Err(error.into());
            }
        };
        let write = if self.postgres_storage.is_some() {
            self.commit_database_snapshot(accounts.clone(), None, None)
        } else {
            atomic_write_json_outcome(&self.data_dir.join("accounts.json"), &raw)
        };
        if let Err(failure) = &write {
            if !failure.published {
                *player = before;
                return Err(
                    anyhow::anyhow!("Account reward not committed: {}", failure.error).into(),
                );
            }
        }
        // Rename has published this exact reward and its used-code marker.
        // Never refund it after publication, even if directory sync fails.
        if let Some(mut account) = self.accounts.get_mut(&player.user_id) {
            update_account_from_player(&mut account, player);
        }
        if let Some(tx) = &self.account_persist_tx {
            if tx.is_closed() {
                tracing::error!("Account persistence worker stopped");
            }
            tx.send_modify(|pending| {
                *pending = (pending.0.saturating_add(1), accounts);
            });
        }
        if let Err(failure) = write {
            if self.postgres_storage.is_some() {
                return Err(PlayerTransactionError {
                    published: true,
                    error: anyhow::anyhow!(failure.error),
                });
            }
            if let Err(error) = sync_json_directory(&self.data_dir) {
                return Err(PlayerTransactionError {
                    published: true,
                    error: anyhow::anyhow!(
                        "Account reward published; durability pending: {}; {}",
                        failure.error,
                        error
                    ),
                });
            }
        }
        Ok(result)
    }

    /// Caller holds the player's room lock. The closure changes only this
    /// OnlinePlayer: it must neither mutate escrow/sects nor send packets.
    /// account_save_lock serializes this journal with all other durable writers;
    /// no market lock is acquired while a room lock is held. A complete player
    /// clone (vitals, cooldowns, state sequence and combat clock included) is
    /// restored on every failure before journal publication.
    pub(crate) fn transact_player_state(
        &self,
        player: &mut OnlinePlayer,
        mutate: impl FnOnce(&mut OnlinePlayer) -> (Value, bool),
    ) -> Result<Value, PlayerTransactionError> {
        if !self.transaction_storage_ready() {
            return Err(anyhow::anyhow!("PostgreSQL player transactions are disabled").into());
        }
        let _guard = self
            .account_save_lock
            .lock()
            .unwrap_or_else(|error| error.into_inner());
        recover(&self.data_dir)?;
        if !self.accounts.contains_key(&player.user_id) {
            return Err(anyhow::anyhow!("Cannot commit without an authenticated account").into());
        }
        let before = player.clone();
        let (result, changed) = mutate(player);
        if !changed || result.get("ok").and_then(Value::as_bool) != Some(true) {
            *player = before;
            return Ok(result);
        }
        let prepared = (|| {
            let mut accounts: Vec<AccountRecord> =
                self.accounts.iter().map(|a| a.value().clone()).collect();
            let account = accounts
                .iter_mut()
                .find(|a| a.user_id == player.user_id)
                .context("Player account disappeared before commit")?;
            update_account_from_player(account, player);
            serde_json::to_string_pretty(&MarketJournal {
                version: 1,
                id: Uuid::new_v4().to_string(),
                accounts,
                market: self.market.iter().map(|a| a.value().clone()).collect(),
                sects: None,
            })
            .context("Cannot serialize player transaction")
        })();
        let raw = match prepared {
            Ok(raw) => raw,
            Err(error) => {
                *player = before;
                return Err(error.into());
            }
        };
        let write = if self.postgres_storage.is_some() {
            let journal: MarketJournal = serde_json::from_str(&raw).map_err(anyhow::Error::from)?;
            self.commit_database_snapshot(journal.accounts, Some(journal.market), journal.sects)
        } else {
            atomic_write_json_outcome(&self.data_dir.join(JOURNAL_FILE), &raw)
        };
        if let Err(failure) = &write {
            if !failure.published {
                *player = before;
                return Err(
                    anyhow::anyhow!("Player journal not committed: {}", failure.error).into(),
                );
            }
        }
        if let Some(mut account) = self.accounts.get_mut(&player.user_id) {
            update_account_from_player(&mut account, player);
        }
        if let Err(failure) = write {
            if self.postgres_storage.is_some() {
                return Err(PlayerTransactionError {
                    published: true,
                    error: anyhow::anyhow!(failure.error),
                });
            }
            if let Err(error) = sync_json_directory(&self.data_dir) {
                return Err(PlayerTransactionError {
                    published: true,
                    error: anyhow::anyhow!(
                        "Player journal published; durability pending: {}; {}",
                        failure.error,
                        error
                    ),
                });
            }
        }
        if let Err(error) = recover(&self.data_dir) {
            tracing::error!(%error, "Player transaction committed in journal; snapshot recovery is pending");
        }
        Ok(result)
    }

    /// The caller holds market_lock and the player's room write lock. The
    /// closure returns (response, changed); receipt lookups belong inside it
    /// so pending persistence is resolved before any cached success is sent.
    pub fn transact_market(
        &self,
        player: &mut OnlinePlayer,
        mutate: impl FnOnce(&mut OnlinePlayer) -> (Value, bool),
    ) -> anyhow::Result<Value> {
        anyhow::ensure!(
            self.transaction_storage_ready(),
            "PostgreSQL market writes are disabled"
        );
        let _guard = self
            .account_save_lock
            .lock()
            .unwrap_or_else(|error| error.into_inner());
        recover(&self.data_dir)?;
        anyhow::ensure!(
            self.accounts.contains_key(&player.user_id),
            "Cannot trade without an authenticated account"
        );

        let old_save = player.save.clone();
        let old_market: Vec<MarketListing> = self
            .market
            .iter()
            .map(|entry| entry.value().clone())
            .collect();
        let (result, changed) = mutate(player);
        if !changed || result.get("ok").and_then(Value::as_bool) != Some(true) {
            if changed {
                player.save = old_save;
                restore_market(self, old_market);
            }
            return Ok(result);
        }

        let prepared = (|| {
            let mut accounts: Vec<AccountRecord> = self
                .accounts
                .iter()
                .map(|entry| entry.value().clone())
                .collect();
            let account = accounts
                .iter_mut()
                .find(|account| account.user_id == player.user_id)
                .context("Trading account disappeared before commit")?;
            update_account_from_player(account, player);
            let journal = MarketJournal {
                version: 1,
                id: Uuid::new_v4().to_string(),
                accounts,
                market: self
                    .market
                    .iter()
                    .map(|entry| entry.value().clone())
                    .collect(),
                sects: None,
            };
            serde_json::to_string_pretty(&journal).context("Cannot serialize market transaction")
        })();
        let raw = match prepared {
            Ok(raw) => raw,
            Err(error) => {
                player.save = old_save;
                restore_market(self, old_market);
                return Err(error);
            }
        };
        let write = if self.postgres_storage.is_some() {
            let journal: MarketJournal = serde_json::from_str(&raw)?;
            self.commit_database_snapshot(journal.accounts, Some(journal.market), journal.sects)
        } else {
            atomic_write_json_outcome(&self.data_dir.join(JOURNAL_FILE), &raw)
        };
        if let Err(failure) = &write {
            if !failure.published {
                player.save = old_save;
                restore_market(self, old_market);
                return Err(std::io::Error::new(
                    failure.error.kind(),
                    failure.error.to_string(),
                ))
                .context("Market journal was not committed; transaction rolled back");
            }
        }

        // Once published, a journal may be replayed after restart. Preserve its
        // account/escrow changes and receipt even if directory fsync failed.
        if let Some(mut account) = self.accounts.get_mut(&player.user_id) {
            update_account_from_player(&mut account, player);
        }
        if let Err(failure) = write {
            if self.postgres_storage.is_some() {
                return Err(anyhow::anyhow!(failure.error));
            }
            sync_json_directory(&self.data_dir).with_context(|| {
                format!(
                    "Market journal was published but durability is pending: {}",
                    failure.error
                )
            })?;
        }

        // A synchronized journal is the commit record. Failure to materialize
        // it does not undo a committed trade; later writers fail closed until
        // they can recover it. The response receipt is in the durable journal.
        if let Err(error) = recover(&self.data_dir) {
            tracing::error!(%error, "Market trade committed in journal; snapshot recovery is pending");
        }
        Ok(result)
    }

    /// The caller holds market_lock and the player's room write lock. Resolve
    /// prior commits before the closure, including any cached receipt lookup.
    /// Both JSON journal and PostgreSQL snapshot commit these collections
    /// together, including the member's live sect affiliation.
    pub fn transact_sect_task(
        &self,
        player: &mut OnlinePlayer,
        mutate: impl FnOnce(&mut OnlinePlayer) -> (Value, bool),
    ) -> anyhow::Result<Value> {
        anyhow::ensure!(
            self.transaction_storage_ready(),
            "PostgreSQL sect task rewards are disabled"
        );
        let _guard = self
            .account_save_lock
            .lock()
            .unwrap_or_else(|error| error.into_inner());
        recover(&self.data_dir)?;
        anyhow::ensure!(
            self.accounts.contains_key(&player.user_id),
            "Cannot complete a sect task without an authenticated account"
        );
        let old_player = player.clone();
        let old_sects: Vec<SectRecord> = self
            .sects
            .iter()
            .map(|entry| entry.value().clone())
            .collect();
        let rollback = |player: &mut OnlinePlayer| {
            *player = old_player.clone();
            self.sects.clear();
            for sect in &old_sects {
                self.sects.insert(sect.id.clone(), sect.clone());
            }
        };
        let (result, changed) = mutate(player);
        if !changed || result.get("ok").and_then(Value::as_bool) != Some(true) {
            if changed {
                rollback(player);
            }
            return Ok(result);
        }
        let prepared = (|| {
            let mut accounts: Vec<AccountRecord> = self
                .accounts
                .iter()
                .map(|entry| entry.value().clone())
                .collect();
            let account = accounts
                .iter_mut()
                .find(|account| account.user_id == player.user_id)
                .context("Task account disappeared before commit")?;
            update_account_from_player(account, player);
            serde_json::to_string_pretty(&MarketJournal {
                version: 1,
                id: Uuid::new_v4().to_string(),
                accounts,
                market: self
                    .market
                    .iter()
                    .map(|entry| entry.value().clone())
                    .collect(),
                sects: Some(
                    self.sects
                        .iter()
                        .map(|entry| entry.value().clone())
                        .collect(),
                ),
            })
            .context("Cannot serialize sect task transaction")
        })();
        let raw = match prepared {
            Ok(raw) => raw,
            Err(error) => {
                rollback(player);
                return Err(error);
            }
        };
        let write = if self.postgres_storage.is_some() {
            let journal: MarketJournal = serde_json::from_str(&raw)?;
            self.commit_database_snapshot(journal.accounts, Some(journal.market), journal.sects)
        } else {
            atomic_write_json_outcome(&self.data_dir.join(JOURNAL_FILE), &raw)
        };
        if let Err(failure) = &write {
            if !failure.published {
                rollback(player);
                return Err(std::io::Error::new(
                    failure.error.kind(),
                    failure.error.to_string(),
                ))
                .context("Sect task journal was not committed; transaction rolled back");
            }
        }
        // A published commit may survive a restart: retain the reward and its
        // receipt even when its directory fsync needs another attempt.
        if let Some(mut account) = self.accounts.get_mut(&player.user_id) {
            update_account_from_player(&mut account, player);
        }
        if let Err(failure) = write {
            if self.postgres_storage.is_some() {
                return Err(anyhow::anyhow!(failure.error));
            }
            sync_json_directory(&self.data_dir).with_context(|| {
                format!(
                    "Sect task journal published but durability is pending: {}",
                    failure.error
                )
            })?;
        }
        if let Err(error) = recover(&self.data_dir) {
            tracing::error!(%error, "Sect task committed in journal; snapshot recovery is pending");
        }
        Ok(result)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state::{test_support, JSON_DIRECTORY_SYNC_FAILURES};
    use serde_json::json;
    use std::sync::Arc;

    struct SyncFailures;

    impl SyncFailures {
        fn at(calls: Vec<usize>) -> Self {
            JSON_DIRECTORY_SYNC_FAILURES.with(|pending| *pending.borrow_mut() = calls);
            Self
        }
    }

    impl Drop for SyncFailures {
        fn drop(&mut self) {
            JSON_DIRECTORY_SYNC_FAILURES.with(|pending| pending.borrow_mut().clear());
        }
    }

    fn fixture() -> (Arc<AppState>, OnlinePlayer) {
        let state = test_support::state();
        let account = state.create_or_get_guest("journal", &crate::config::ServerConfig::default());
        let mut player = test_support::player(&state);
        player.id = account.user_id.clone();
        player.user_id = account.user_id;
        player.save["bag"] = json!({"linh_ngu":4});
        update_account_from_player(
            &mut state.accounts.get_mut(&player.user_id).unwrap(),
            &player,
        );
        state.try_save_accounts().unwrap();
        (state, player)
    }

    fn listing(player: &OnlinePlayer) -> MarketListing {
        MarketListing {
            id: "journal-escrow".into(),
            seller_id: player.id.clone(),
            seller_name: player.name.clone(),
            item_id: "linh_ngu".into(),
            qty: 2,
            price: 101,
            created_at: AppState::now_ms(),
            sold: false,
            claimed: false,
            auction: None,
        }
    }

    fn stage_trade(state: &AppState, player: &mut OnlinePlayer) -> Value {
        player.save["bag"]["linh_ngu"] = json!(2);
        let result = json!({"ok":true,"listingId":"journal-escrow"});
        player.save["flags"]["market_requests"] = json!({"once":{"result":result}});
        let listing = listing(player);
        state.market.insert(listing.id.clone(), listing);
        result
    }

    fn saved_accounts(state: &AppState) -> Vec<AccountRecord> {
        serde_json::from_str(
            &std::fs::read_to_string(state.data_dir.join("accounts.json")).unwrap(),
        )
        .unwrap()
    }

    #[test]
    fn party_admission_commits_every_member_and_rolls_back_every_runtime_on_write_failure() {
        let (state, first) = fixture();
        let account =
            state.create_or_get_guest("journal-party", &crate::config::ServerConfig::default());
        let mut second = first.clone();
        second.id = account.user_id.clone();
        second.user_id = account.user_id;
        let mut players = vec![first, second];
        let before = players.clone();
        let path = state.data_dir.join(JOURNAL_FILE);
        let result = state.transact_players_state(&mut players, |players| {
            for p in players {
                p.save["stones"] = json!(7);
                p.map_id = "huyet_sac".into();
                p.hp = 1.;
                p.state_q += 1;
            }
            std::fs::create_dir(&path).unwrap();
            (json!({"ok":true}), true)
        });
        assert!(!result.unwrap_err().published);
        for (p, old) in players.iter().zip(&before) {
            assert_eq!(p.persisted_save(), old.persisted_save());
            assert_eq!(p.map_id, old.map_id);
            assert_eq!(p.state_q, old.state_q);
        }
        std::fs::remove_dir(path).unwrap();
        state
            .transact_players_state(&mut players, |players| {
                for p in players {
                    p.save["stones"] = json!(7);
                    p.save["svActivity"] = json!({"id":"party-once"});
                    p.map_id = "huyet_sac".into();
                }
                (json!({"ok":true}), true)
            })
            .unwrap();
        let saved = saved_accounts(&state);
        for p in &players {
            let account = saved.iter().find(|a| a.user_id == p.user_id).unwrap();
            assert_eq!(account.save["svActivity"]["id"], "party-once");
            assert_eq!(account.save["stones"], 7);
            assert_eq!(account.map_id, "huyet_sac");
        }
        let mut duplicates = vec![players[0].clone(), players[0].clone()];
        let mut ran = false;
        assert!(state
            .transact_players_state(&mut duplicates, |_| {
                ran = true;
                (json!({"ok":true}), true)
            })
            .is_err());
        assert!(!ran);
    }

    #[test]
    fn single_account_published_sync_failure_keeps_reward_and_used_marker_exactly_once() {
        let (state, mut player) = fixture();
        let before = player.save["stones"].as_i64().unwrap();
        // Recover sync succeeds, then both post-rename sync attempts fail.
        let failures = SyncFailures::at(vec![2, 3]);
        let error = state
            .transact_player_account(&mut player, |player| {
                state.accounts.get_mut(&player.user_id).unwrap().token =
                    "rotated-during-reward".into();
                player.save["stones"] = json!(before + 200);
                player.save["usedGiftcodes"] = json!(["SYNC_ONCE"]);
                (json!({"ok":true}), true)
            })
            .unwrap_err();
        assert!(error.published);
        assert_eq!(player.save["stones"], before + 200);
        assert_eq!(
            state.accounts.get(&player.user_id).unwrap().save["usedGiftcodes"],
            json!(["SYNC_ONCE"])
        );
        assert_eq!(saved_accounts(&state)[0].save["stones"], before + 200);
        assert_eq!(saved_accounts(&state)[0].token, "rotated-during-reward");
        drop(failures);
        let retry = state
            .transact_player_account(&mut player, |player| {
                assert_eq!(player.save["usedGiftcodes"], json!(["SYNC_ONCE"]));
                (json!({"ok":false,"why":"already used"}), false)
            })
            .unwrap();
        assert_eq!(retry["ok"], false);
        assert_eq!(player.save["stones"], before + 200);
        assert_eq!(saved_accounts(&state)[0].save["stones"], before + 200);
    }

    #[tokio::test]
    async fn single_account_reward_mirrors_only_the_published_local_snapshot() {
        let (mut state, mut player) = fixture();
        let (tx, mut mirror) = tokio::sync::watch::channel((0, Vec::<AccountRecord>::new()));
        let mutable = Arc::get_mut(&mut state).unwrap();
        mutable.db_pool = Some(
            sqlx::postgres::PgPoolOptions::new()
                .connect_lazy("postgres://test:test@127.0.0.1:1/test")
                .unwrap(),
        );
        mutable.account_persist_tx = Some(tx);
        let before = player.save.clone();
        let path = state.data_dir.join("accounts.json");
        std::fs::remove_file(&path).unwrap();
        std::fs::create_dir(&path).unwrap();
        assert!(state
            .transact_player_account(&mut player, |player| {
                player.save["usedGiftcodes"] = json!(["MIRROR"]);
                (json!({"ok":true}), true)
            })
            .is_err());
        assert_eq!(player.save, before);
        assert!(!mirror.has_changed().unwrap());
        std::fs::remove_dir(&path).unwrap();
        state
            .transact_player_account(&mut player, |player| {
                player.save["usedGiftcodes"] = json!(["MIRROR"]);
                (json!({"ok":true}), true)
            })
            .unwrap();
        assert!(mirror.has_changed().unwrap());
        let mirrored = mirror.borrow_and_update().clone();
        assert_eq!(mirrored.0, 1);
        assert_eq!(mirrored.1[0].save["usedGiftcodes"], json!(["MIRROR"]));
        assert_eq!(
            saved_accounts(&state)[0].save["usedGiftcodes"],
            json!(["MIRROR"])
        );
    }

    #[test]
    fn player_transaction_unpublished_failure_restores_complete_runtime_and_keeps_rotated_auth() {
        let (state, mut player) = fixture();
        player.state_q = 27;
        player.last_combat_ms = 987;
        player.skill_ready_at.insert("existing".into(), 456);
        let before = player.clone();
        let account_before = state.accounts.get(&player.user_id).unwrap().save.clone();
        let disk_before = std::fs::read(state.data_dir.join("accounts.json")).unwrap();
        let path = state.data_dir.join(JOURNAL_FILE);
        let result = state.transact_player_state(&mut player, |p| {
            p.save["stones"] = json!(0);
            p.mp = 0.0;
            p.hp = 1.0;
            p.state_q += 1;
            p.last_combat_ms = 1111;
            p.skill_ready_at.insert("_formation_tu_linh".into(), 9999);
            p.x = 12.0;
            state.accounts.get_mut(&p.user_id).unwrap().token = "rotated-while-staging".into();
            std::fs::create_dir(&path).unwrap();
            (json!({"ok":true}), true)
        });
        assert!(!result.unwrap_err().published);
        assert_eq!(player.persisted_save(), before.persisted_save());
        assert_eq!(player.state_q, before.state_q);
        assert_eq!(player.x, before.x);
        assert_eq!(
            state.accounts.get(&player.user_id).unwrap().save,
            account_before
        );
        assert_eq!(
            state.accounts.get(&player.user_id).unwrap().token,
            "rotated-while-staging"
        );
        assert_eq!(
            std::fs::read(state.data_dir.join("accounts.json")).unwrap(),
            disk_before
        );
        std::fs::remove_dir(path).unwrap();
    }

    #[test]
    fn player_transaction_published_sync_failure_preserves_vitals_receipt_and_recovers_once() {
        let (state, mut player) = fixture();
        let before_mp = player.mp;
        {
            let _failure = SyncFailures::at(vec![2, 3]);
            let error = state
                .transact_player_state(&mut player, |p| {
                    p.mp -= 10.0;
                    p.save["flags"]["formation_requests"]["once"] = json!({"formationId":"once"});
                    p.skill_ready_at.insert("_formation_tu_linh".into(), 9999);
                    (json!({"ok":true}), true)
                })
                .unwrap_err();
            assert!(error.published);
        }
        assert_eq!(player.mp, before_mp - 10.0);
        assert_eq!(
            state.accounts.get(&player.user_id).unwrap().save,
            player.persisted_save()
        );
        let mut ran = false;
        {
            let _failure = SyncFailures::at(vec![1]);
            assert!(
                !state
                    .transact_player_state(&mut player, |_| {
                        ran = true;
                        (json!({"ok":true}), false)
                    })
                    .unwrap_err()
                    .published
            );
        }
        assert!(!ran);
        assert!(player.save["flags"]["formation_requests"]["once"].is_object());
        state
            .transact_player_state(&mut player, |_| (json!({"ok":true}), false))
            .unwrap();
        assert_eq!(player.mp, before_mp - 10.0);
        assert_eq!(saved_accounts(&state)[0].save, player.persisted_save());
        assert!(!state.data_dir.join(JOURNAL_FILE).exists());
    }

    #[tokio::test]
    async fn player_transaction_postgres_and_missing_auth_fail_before_mutation() {
        let (mut state, mut player) = fixture();
        state.accounts.remove(&player.user_id);
        let before = player.persisted_save();
        let mut ran = false;
        assert!(state
            .transact_player_state(&mut player, |_| {
                ran = true;
                (json!({"ok":true}), true)
            })
            .is_err());
        assert!(!ran);
        Arc::get_mut(&mut state).unwrap().db_pool = Some(
            sqlx::postgres::PgPoolOptions::new()
                .connect_lazy("postgres://test:test@127.0.0.1:1/test")
                .unwrap(),
        );
        assert!(state
            .transact_player_state(&mut player, |_| {
                ran = true;
                (json!({"ok":true}), true)
            })
            .is_err());
        assert!(!ran);
        assert_eq!(player.persisted_save(), before);
    }

    #[tokio::test(flavor = "current_thread")]
    async fn formation_published_activation_and_upkeep_recover_without_second_debit() {
        use crate::systems::formation;
        let (state, mut player) = fixture();
        player.save["realm"] = json!("truc_co_1");
        player.save["stones"] = json!(100);
        player.save["bag"]["tran_ban_tu_linh"] = json!(1);
        player.mp = 100.0;
        update_account_from_player(
            &mut state.accounts.get_mut(&player.user_id).unwrap(),
            &player,
        );
        state.try_save_accounts().unwrap();
        let id = player.id.clone();
        let user_id = player.user_id.clone();
        let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel();
        player.tx = tx;
        let room = state.get_or_create_room("tan_vien", 1);
        room.write().await.players.insert(id.clone(), player);
        let request = json!({"op":"formation","act":"begin","protocol":1,"ep":1,
            "requestId":"published-once","defId":"tu_linh","upkeepBudget":15});
        {
            // begin first resolves pending work, then its actual transaction
            // resolves again; publication is the third directory sync.
            let _failure = SyncFailures::at(vec![3, 4]);
            formation::handle(&state, &room, &id, &request).await;
        }
        let packets: Vec<Value> = std::iter::from_fn(|| rx.try_recv().ok())
            .map(|raw| serde_json::from_str(&raw).unwrap())
            .collect();
        assert!(packets.iter().any(|p| p["why"] == "persistence_pending"
            && p["applied"] == true
            && p["retryable"] == true));
        assert!(!packets.iter().any(|p| p["act"] == "active"));
        {
            let room = room.read().await;
            assert_eq!(room.players[&id].save["stones"], 97);
            assert_eq!(room.players[&id].mp, 90.0);
            assert_eq!(
                room.formations.values().next().unwrap()["persistencePending"],
                true
            );
            assert_eq!(
                formation::state_packet(&state, &room, &room.players[&id], AppState::now_ms())
                    ["formations"],
                json!([])
            );
        }
        {
            let _failure = SyncFailures::at(vec![1]);
            formation::handle(&state, &room, &id, &request).await;
        }
        let packets: Vec<Value> = std::iter::from_fn(|| rx.try_recv().ok())
            .map(|raw| serde_json::from_str(&raw).unwrap())
            .collect();
        assert!(packets
            .iter()
            .any(|p| p["why"] == "persistence_pending" && p["applied"] == true));
        assert!(!packets.iter().any(|p| p["act"] == "active"));
        formation::handle(&state, &room, &id, &request).await;
        let packets: Vec<Value> = std::iter::from_fn(|| rx.try_recv().ok())
            .map(|raw| serde_json::from_str(&raw).unwrap())
            .collect();
        assert!(packets
            .iter()
            .any(|p| p["act"] == "active" && p["requestId"] == "published-once"));
        let activated_revision = packets.iter().find(|p| p["act"] == "active").unwrap()["revision"]
            .as_u64()
            .unwrap();
        assert!(activated_revision > 1);
        let mut room = room.write().await;
        let formation_id = room.formations.keys().next().unwrap().clone();
        let due = room.formations[&formation_id]["nextUpkeepAt"]
            .as_i64()
            .unwrap();
        assert_eq!(room.players[&id].save["stones"], 97);
        assert_eq!(room.players[&id].mp, 90.0);
        {
            let _failure = SyncFailures::at(vec![2, 3]);
            formation::tick(&state, &mut room, due);
        }
        assert_eq!(room.players[&id].save["stones"], 96);
        assert_eq!(room.formations[&formation_id]["budgetSpent"], 2);
        assert_eq!(room.formations[&formation_id]["persistencePending"], true);
        {
            let _failure = SyncFailures::at(vec![1]);
            formation::tick(&state, &mut room, due);
        }
        assert_eq!(room.players[&id].save["stones"], 96);
        formation::tick(&state, &mut room, due);
        assert_eq!(room.players[&id].save["stones"], 96);
        assert_eq!(room.formations[&formation_id]["persistencePending"], false);
        assert!(room.formations[&formation_id]["revision"].as_u64().unwrap() > activated_revision);
        assert!(room.formation_rev > activated_revision);
        assert_eq!(
            saved_accounts(&state)
                .iter()
                .find(|a| a.user_id == user_id)
                .unwrap()
                .save["stones"],
            96
        );
        assert!(!state.data_dir.join(JOURNAL_FILE).exists());
    }

    #[test]
    fn unpublished_journal_write_failure_rolls_back_player_account_and_escrow() {
        let (state, mut player) = fixture();
        let before = player.save.clone();
        let disk_before = std::fs::read(state.data_dir.join("accounts.json")).unwrap();
        let journal_path = state.data_dir.join(JOURNAL_FILE);
        let outcome = state.transact_market(&mut player, |player| {
            let result = stage_trade(&state, player);
            // Real rename failure after mutation and serialization: a regular
            // temporary journal cannot replace this directory.
            std::fs::create_dir(&journal_path).unwrap();
            (result, true)
        });
        assert!(outcome.is_err());
        assert_eq!(player.save, before);
        assert!(state.market.is_empty());
        assert_eq!(
            state.accounts.get(&player.user_id).unwrap().save["bag"]["linh_ngu"],
            4
        );
        assert_eq!(
            std::fs::read(state.data_dir.join("accounts.json")).unwrap(),
            disk_before
        );
        std::fs::remove_dir(journal_path).unwrap();
        assert!(
            state
                .transact_market(&mut player, |player| (stage_trade(&state, player), true))
                .unwrap()["ok"]
                == true
        );
    }

    #[test]
    fn startup_recovers_both_snapshots_from_every_partial_commit_phase() {
        for snapshots_written in 0..=2 {
            let (state, mut player) = fixture();
            let token = state.accounts.get(&player.user_id).unwrap().token.clone();
            atomic_write_json(&state.data_dir.join("market.json"), "[]").unwrap();
            stage_trade(&state, &mut player);
            let mut accounts = saved_accounts(&state);
            update_account_from_player(&mut accounts[0], &player);
            let journal = MarketJournal {
                version: 1,
                id: Uuid::new_v4().to_string(),
                accounts,
                market: vec![listing(&player)],
                sects: None,
            };
            atomic_write_json(
                &state.data_dir.join(JOURNAL_FILE),
                &serde_json::to_string(&journal).unwrap(),
            )
            .unwrap();
            if snapshots_written >= 1 {
                atomic_write_json(
                    &state.data_dir.join("accounts.json"),
                    &serde_json::to_string(&journal.accounts).unwrap(),
                )
                .unwrap();
            }
            if snapshots_written >= 2 {
                atomic_write_json(
                    &state.data_dir.join("market.json"),
                    &serde_json::to_string(&journal.market).unwrap(),
                )
                .unwrap();
            }
            std::fs::write(
                state.data_dir.join("game_data.json"),
                include_str!("../data/game_data.json"),
            )
            .unwrap();
            std::fs::write(
                state.data_dir.join("world_data.json"),
                include_str!("../data/world_data.json"),
            )
            .unwrap();
            let restarted = AppState::new(state.base_dir.clone(), None).unwrap();
            let account = restarted.accounts.get(&player.user_id).unwrap();
            assert_eq!(
                account.save["bag"]["linh_ngu"], 2,
                "phase {snapshots_written}"
            );
            assert_eq!(
                account.save["flags"]["market_requests"]["once"]["result"]["ok"],
                true
            );
            assert_eq!(account.token, token);
            assert_eq!(restarted.market.len(), 1);
            assert_eq!(restarted.market.get("journal-escrow").unwrap().qty, 2);
            assert!(!state.data_dir.join(JOURNAL_FILE).exists());
        }
    }

    #[test]
    fn published_journal_sync_failure_keeps_trade_and_receipt_until_recovery() {
        let (state, mut player) = fixture();
        // The journal rename succeeds; both its directory fsync and the
        // immediate retry fail. Publication cannot safely be rolled back.
        let failures = SyncFailures::at(vec![2, 3]);
        let outcome =
            state.transact_market(&mut player, |player| (stage_trade(&state, player), true));
        assert!(outcome.is_err());
        assert_eq!(player.save["bag"]["linh_ngu"], 2);
        assert_eq!(
            state.accounts.get(&player.user_id).unwrap().save["bag"]["linh_ngu"],
            2
        );
        assert_eq!(state.market.len(), 1);
        assert!(state.data_dir.join(JOURNAL_FILE).is_file());
        drop(failures);
        let replay = state
            .transact_market(&mut player, |player| {
                (
                    player.save["flags"]["market_requests"]["once"]["result"].clone(),
                    false,
                )
            })
            .unwrap();
        assert_eq!(replay["ok"], true);
        assert_eq!(player.save["bag"]["linh_ngu"], 2);
        assert_eq!(saved_accounts(&state)[0].save["bag"]["linh_ngu"], 2);
        assert!(!state.data_dir.join(JOURNAL_FILE).exists());
    }

    #[tokio::test(flavor = "current_thread")]
    async fn inventory_published_sync_failure_replays_same_rid_without_second_consumption() {
        use crate::systems::{combat::bag_item_count, inventory::handle_inventory_cmd};
        for (cmd, item) in [
            ("item.tayNiem", "thiet_kiem"),
            ("hop.mo", "hop_qua_tan_thu"),
        ] {
            let (state, mut player) = fixture();
            let pid = player.id.clone();
            let uid = player.user_id.clone();
            player.save["realm"] = json!("luyen_khi_1");
            player.save["bag"] = json!({"thiet_kiem":3,"tay_niem_phu":3,"hop_qua_tan_thu":3});
            player.save["bound"] = json!({"thiet_kiem":3});
            let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel();
            player.tx = tx;
            update_account_from_player(&mut state.accounts.get_mut(&uid).unwrap(), &player);
            state.try_save_accounts().unwrap();
            state
                .active_sessions
                .insert(uid.clone(), "server-owned-session".into());
            let room = state.get_or_create_room("tan_vien", 1);
            room.write().await.players.insert(pid.clone(), player);
            let payload = json!({"itemId":item,"rid":41,"_serverSession":"forged"});
            let faults = SyncFailures::at(vec![2, 3]);
            let result = handle_inventory_cmd(&state, &room, &pid, cmd, &payload)
                .await
                .unwrap();
            assert_eq!(result["ok"], false, "{cmd}");
            assert_eq!(result["code"], "inventory_persistence_pending");
            assert_eq!(result["applied"], true);
            assert_eq!(result["retryable"], true);
            assert!(state.data_dir.join(JOURNAL_FILE).is_file());
            let after = room.read().await.players[&pid].save.clone();
            let event: Value = serde_json::from_str(&rx.try_recv().unwrap()).unwrap();
            assert_eq!(event["reason"], "inventory.persistencePending");
            assert_eq!(event["save"]["bag"], after["bag"]);
            assert_eq!(state.accounts.get(&uid).unwrap().save["bag"], after["bag"]);
            drop(faults);
            let still_blocked = SyncFailures::at(vec![1]);
            let blocked_replay = handle_inventory_cmd(&state, &room, &pid, cmd, &payload)
                .await
                .unwrap();
            assert_eq!(blocked_replay["ok"], false);
            assert_eq!(blocked_replay["pending"], true);
            assert_eq!(room.read().await.players[&pid].save, after);
            assert!(state.data_dir.join(JOURNAL_FILE).exists());
            drop(still_blocked);
            // Recovery happens before the receipt lookup, so a replay cannot
            // report success while the commit is still unsynchronized.
            let replay = handle_inventory_cmd(&state, &room, &pid, cmd, &payload)
                .await
                .unwrap();
            assert_eq!(replay["ok"], true, "{cmd}");
            assert_eq!(room.read().await.players[&pid].save, after);
            assert_eq!(saved_accounts(&state)[0].save["bag"], after["bag"]);
            assert!(!state.data_dir.join(JOURNAL_FILE).exists());
            let spent = if cmd == "item.tayNiem" {
                "tay_niem_phu"
            } else {
                item
            };
            assert_eq!(bag_item_count(&after, spent), 2);
            if cmd == "hop.mo" {
                assert_eq!(bag_item_count(&after, "manh_yeu_dan_cap_3"), 1);
            } else {
                assert_eq!(after["bound"]["thiet_kiem"], 2);
            }
            // A fresh rid deliberately performs another single valid action.
            let fresh =
                handle_inventory_cmd(&state, &room, &pid, cmd, &json!({"itemId":item,"rid":42}))
                    .await
                    .unwrap();
            assert_eq!(fresh["ok"], true);
            assert_eq!(
                bag_item_count(&room.read().await.players[&pid].save, spent),
                1
            );
        }
    }

    #[tokio::test(flavor = "current_thread")]
    async fn medal_shop_published_sync_failure_replays_public_request_id_without_second_charge() {
        use crate::systems::{combat::bag_item_count, social_activities::handle_social_cmd};
        let (state, mut player) = fixture();
        let pid = player.id.clone();
        let uid = player.user_id.clone();
        player.save["bag"] = json!({"chien_huan":10});
        let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel();
        player.tx = tx;
        update_account_from_player(&mut state.accounts.get_mut(&uid).unwrap(), &player);
        state.try_save_accounts().unwrap();
        state
            .active_sessions
            .insert(uid.clone(), "medal-server-session".into());
        let room = state.get_or_create_room("tan_vien", 1);
        room.write().await.players.insert(pid.clone(), player);
        let row = state.world_data["LamLang"]["TIEM"]
            .as_array()
            .unwrap()
            .iter()
            .find(|row| row["id"] == "phu_thanh_tam")
            .unwrap();
        let payload = json!({"ma":row["ma"],"requestId":"medal-once","rid":1,"gia":0,"n":999});
        let faults = SyncFailures::at(vec![2, 3]);
        let pending = handle_social_cmd(&state, &room, &pid, "lamlang.doi", &payload)
            .await
            .unwrap();
        assert_eq!(pending["ok"], false);
        assert_eq!(pending["applied"], true);
        assert_eq!(pending["pending"], true);
        assert_eq!(pending["chienHuan"], 7);
        let after = room.read().await.players[&pid].save.clone();
        let event: Value = serde_json::from_str(&rx.try_recv().unwrap()).unwrap();
        assert_eq!(event["reason"], "lamlang.persistencePending");
        assert_eq!(event["save"]["bag"], after["bag"]);
        assert_eq!(bag_item_count(&after, "phu_thanh_tam"), 1);
        assert!(state.data_dir.join(JOURNAL_FILE).is_file());
        drop(faults);
        let faults = SyncFailures::at(vec![1]);
        let blocked = handle_social_cmd(&state, &room, &pid, "lamlang.doi", &payload)
            .await
            .unwrap();
        assert_eq!(blocked["applied"], true);
        assert_eq!(blocked["pending"], true);
        assert_eq!(room.read().await.players[&pid].save, after);
        drop(faults);
        let mut replay = payload.clone();
        replay["rid"] = json!(2);
        let recovered = handle_social_cmd(&state, &room, &pid, "lamlang.doi", &replay)
            .await
            .unwrap();
        assert_eq!(recovered["ok"], true);
        assert_eq!(recovered["chienHuan"], 7);
        assert_eq!(room.read().await.players[&pid].save, after);
        assert_eq!(saved_accounts(&state)[0].save["bag"], after["bag"]);
        assert!(!state.data_dir.join(JOURNAL_FILE).exists());
        replay["requestId"] = json!("medal-next");
        replay["rid"] = json!(3);
        let fresh = handle_social_cmd(&state, &room, &pid, "lamlang.doi", &replay)
            .await
            .unwrap();
        assert_eq!(fresh["ok"], true);
        assert_eq!(fresh["chienHuan"], 4);
        assert_eq!(
            bag_item_count(&room.read().await.players[&pid].save, "phu_thanh_tam"),
            2
        );
    }

    #[test]
    fn unlink_sync_failure_blocks_newer_snapshots_until_directory_is_synchronized() {
        let (state, mut player) = fixture();
        // Fail the journal unlink's fsync, then fail the next writer's initial
        // fsync. That writer must not publish a snapshot behind the journal.
        let _failures = SyncFailures::at(vec![6, 7]);
        assert_eq!(
            state
                .transact_market(&mut player, |player| (stage_trade(&state, player), true))
                .unwrap()["ok"],
            true
        );
        assert!(!state.data_dir.join(JOURNAL_FILE).exists());
        state.accounts.get_mut(&player.user_id).unwrap().save["exp"] = json!(777);
        assert!(state.try_save_accounts().is_err());
        assert_ne!(saved_accounts(&state)[0].save["exp"], 777);
        state.try_save_accounts().unwrap();
        assert_eq!(saved_accounts(&state)[0].save["exp"], 777);
    }

    #[test]
    fn autosave_recovery_preserves_newer_live_progress_and_rotated_credentials() {
        let (state, mut player) = fixture();
        let other =
            state.create_or_get_guest("journal-other", &crate::config::ServerConfig::default());
        let market_path = state.data_dir.join("market.json");
        std::fs::create_dir(&market_path).unwrap();
        assert_eq!(
            state
                .transact_market(&mut player, |player| (stage_trade(&state, player), true))
                .unwrap()["ok"],
            true
        );
        assert!(state.data_dir.join(JOURNAL_FILE).is_file());
        assert!(state.try_save_accounts().is_err());
        assert!(state.try_save_sects().is_err());

        let guard = state.account_save_lock.lock().unwrap();
        let (ready_tx, ready_rx) = std::sync::mpsc::channel();
        let saving_state = state.clone();
        let autosave = std::thread::spawn(move || {
            ready_tx.send(()).unwrap();
            saving_state.try_save_accounts()
        });
        ready_rx
            .recv_timeout(std::time::Duration::from_secs(2))
            .unwrap();
        {
            let mut account = state.accounts.get_mut(&player.user_id).unwrap();
            account.token = "rotated-after-journal".into();
            account.password_hash = "new-password-hash".into();
            account.save["exp"] = json!(888);
        }
        state.accounts.get_mut(&other.user_id).unwrap().save["exp"] = json!(999);
        std::fs::remove_dir(market_path).unwrap();
        drop(guard);
        autosave.join().unwrap().unwrap();

        let accounts = saved_accounts(&state);
        let actor = accounts
            .iter()
            .find(|account| account.user_id == player.user_id)
            .unwrap();
        let other_saved = accounts
            .iter()
            .find(|account| account.user_id == other.user_id)
            .unwrap();
        assert_eq!(actor.save["exp"], 888);
        assert_eq!(actor.save["bag"]["linh_ngu"], 2);
        assert_eq!(actor.token, "rotated-after-journal");
        assert_eq!(actor.password_hash, "new-password-hash");
        assert_eq!(
            state.accounts.get(&player.user_id).unwrap().save["exp"],
            888
        );
        assert_eq!(state.accounts.get(&other.user_id).unwrap().save["exp"], 999);
        assert_eq!(other_saved.save["exp"], 999);
        assert!(!state.data_dir.join(JOURNAL_FILE).exists());
        let market: Vec<MarketListing> = serde_json::from_str(
            &std::fs::read_to_string(state.data_dir.join("market.json")).unwrap(),
        )
        .unwrap();
        assert_eq!(market.len(), 1);
    }

    fn sect_fixture() -> (Arc<AppState>, OnlinePlayer) {
        let (state, player) = fixture();
        state.sects.insert(
            "journal-sect".into(),
            SectRecord {
                id: "journal-sect".into(),
                ten: "Test Sect".into(),
                phe: "chinh_dao".into(),
                chu_id: player.id.clone(),
                chu_ten: player.name.clone(),
                cap: 1,
                quy: 0,
                thong_bao: String::new(),
                co: json!({"congHien":0,"kinhNghiem":0}),
                thanh_vien: vec![json!({"id":player.id,"congHien":0})],
                don_xin: vec![],
            },
        );
        state.try_save_sects().unwrap();
        (state, player)
    }

    fn stage_task(state: &AppState, player: &mut OnlinePlayer) -> Value {
        player.save["bag"]["linh_ngu"] = json!(2);
        let result = json!({"ok":true,"congHien":15});
        player.save["flags"]["sect_nv"] =
            json!({"dang":null,"xong":{"test":true},"requests":{"once":result}});
        let mut sect = state.sects.get_mut("journal-sect").unwrap();
        sect.co["congHien"] = json!(15);
        sect.co["kinhNghiem"] = json!(30);
        sect.thanh_vien[0]["congHien"] = json!(15);
        result
    }

    #[test]
    fn sect_task_unpublished_journal_rolls_back_bag_book_and_sect() {
        let (state, mut player) = sect_fixture();
        let before = player.save.clone();
        let disk_accounts = std::fs::read(state.data_dir.join("accounts.json")).unwrap();
        let disk_sects = std::fs::read(state.data_dir.join("sects.json")).unwrap();
        let path = state.data_dir.join(JOURNAL_FILE);
        let result = state.transact_sect_task(&mut player, |player| {
            let result = stage_task(&state, player);
            std::fs::create_dir(&path).unwrap();
            (result, true)
        });
        assert!(result.is_err());
        assert_eq!(player.save, before);
        assert_eq!(state.sects.get("journal-sect").unwrap().co["congHien"], 0);
        assert_eq!(
            state.accounts.get(&player.user_id).unwrap().save["bag"]["linh_ngu"],
            4
        );
        assert_eq!(
            std::fs::read(state.data_dir.join("accounts.json")).unwrap(),
            disk_accounts
        );
        assert_eq!(
            std::fs::read(state.data_dir.join("sects.json")).unwrap(),
            disk_sects
        );
        std::fs::remove_dir(path).unwrap();
    }

    #[test]
    fn sect_task_published_sync_failure_keeps_receipt_and_fences_other_writers() {
        let (state, mut player) = sect_fixture();
        let failures = SyncFailures::at(vec![2, 3]);
        let result = state.transact_sect_task(&mut player, |player| {
            state.accounts.get_mut(&player.user_id).unwrap().token = "rotated-in-task".into();
            (stage_task(&state, player), true)
        });
        assert!(result.is_err());
        assert_eq!(
            player.save["flags"]["sect_nv"]["requests"]["once"]["ok"],
            true
        );
        assert_eq!(state.sects.get("journal-sect").unwrap().co["congHien"], 15);
        assert!(state.data_dir.join(JOURNAL_FILE).is_file());
        drop(failures);
        let failures = SyncFailures::at(vec![1]);
        let mut ran = false;
        assert!(state
            .transact_market(&mut player, |_| {
                ran = true;
                (json!({"ok":true}), false)
            })
            .is_err());
        assert!(!ran, "a newer trade must not pass pending journal recovery");
        drop(failures);
        let replay = state
            .transact_market(&mut player, |player| {
                (
                    player.save["flags"]["sect_nv"]["requests"]["once"].clone(),
                    false,
                )
            })
            .unwrap();
        assert_eq!(replay["ok"], true);
        assert!(!state.data_dir.join(JOURNAL_FILE).exists());
        let sects: Vec<SectRecord> = serde_json::from_str(
            &std::fs::read_to_string(state.data_dir.join("sects.json")).unwrap(),
        )
        .unwrap();
        assert_eq!(sects[0].co["congHien"], 15);
        assert_eq!(saved_accounts(&state)[0].save["bag"]["linh_ngu"], 2);
        assert_eq!(saved_accounts(&state)[0].token, "rotated-in-task");
        let before = state.sects.get("journal-sect").unwrap().co.clone();
        state
            .transact_sect_task(&mut player, |player| {
                (
                    player.save["flags"]["sect_nv"]["requests"]["once"].clone(),
                    false,
                )
            })
            .unwrap();
        assert_eq!(state.sects.get("journal-sect").unwrap().co, before);
    }

    #[tokio::test]
    async fn sect_task_postgres_rejects_before_running_mutation() {
        let (mut state, mut player) = sect_fixture();
        Arc::get_mut(&mut state).unwrap().db_pool = Some(
            sqlx::postgres::PgPoolOptions::new()
                .connect_lazy("postgres://test:test@127.0.0.1:1/test")
                .unwrap(),
        );
        let before = player.save.clone();
        let mut ran = false;
        assert!(state
            .transact_sect_task(&mut player, |_| {
                ran = true;
                (json!({"ok":true}), true)
            })
            .is_err());
        assert!(!ran);
        assert_eq!(player.save, before);
        assert_eq!(state.sects.get("journal-sect").unwrap().co["congHien"], 0);
        assert!(!state.data_dir.join(JOURNAL_FILE).exists());
    }
}
