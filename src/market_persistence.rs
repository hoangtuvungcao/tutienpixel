//! Commit account balances with market escrow and sect rewards in one SQL transaction.
use super::{AccountRecord, AppState, MarketListing, OnlinePlayer, SectRecord};
use anyhow::Context;
use serde_json::Value;

#[path = "combat_transactions.rs"]
mod combat_transactions;

/// Confirm the original writer still owns authority before a no-change or
/// cached receipt can acknowledge success.
pub(super) fn recover_for_state(state: &AppState) -> anyhow::Result<()> {
    anyhow::ensure!(
        state.transaction_storage_ready(),
        "PostgreSQL transaction writer is unavailable"
    );
    if let Some(storage) = &state.postgres_storage {
        storage
            .recover()
            .map_err(|failure| anyhow::anyhow!(failure.error))?;
    }
    Ok(())
}

fn restore_market(state: &AppState, before: Vec<MarketListing>) {
    state.market.clear();
    for listing in before {
        state.market.insert(listing.id.clone(), listing);
    }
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

fn same_identity(player: &OnlinePlayer, before: &OnlinePlayer) -> bool {
    player.id == before.id && player.user_id == before.user_id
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

impl std::error::Error for PlayerTransactionError {}

impl From<anyhow::Error> for PlayerTransactionError {
    fn from(error: anyhow::Error) -> Self {
        Self {
            published: false,
            error,
        }
    }
}

impl AppState {
    /// Commit a party's admission/reward as one account-scoped patch. The caller owns the
    /// source room and publishes these player copies only after this returns.
    /// All players must be distinct authenticated accounts; the closure may
    /// only mutate this slice and must not send packets or acquire room locks.
    pub(crate) fn transact_players_state(
        &self,
        players: &mut [OnlinePlayer],
        mutate: impl FnOnce(&mut [OnlinePlayer]) -> (Value, bool),
    ) -> Result<Value, PlayerTransactionError> {
        if players.is_empty() {
            return Err(anyhow::anyhow!("Party contains no authenticated accounts").into());
        }
        if !self.transaction_storage_ready() {
            return Err(anyhow::anyhow!("PostgreSQL player transactions are disabled").into());
        }
        let user_ids: Vec<_> = players
            .iter()
            .map(|player| player.user_id.clone())
            .collect();
        let mut unique = std::collections::HashSet::new();
        if user_ids.iter().any(|id| !unique.insert(id.as_str())) {
            return Err(anyhow::anyhow!("Party contains duplicate accounts").into());
        }
        let _guard = self
            .account_save_lock
            .lock_accounts(user_ids.iter().map(String::as_str));
        // Full snapshots, deletion and credentials are excluded until both SQL
        // and canonical publication finish. Unrelated accounts can proceed.
        let mut accounts = Vec::with_capacity(players.len());
        for id in &user_ids {
            let Some(account) = self.accounts.get(id).map(|row| row.value().clone()) else {
                return Err(anyhow::anyhow!("Party contains a missing account").into());
            };
            accounts.push(account);
        }
        let before = players.to_vec();
        let (result, changed) = mutate(players);
        if !changed || result.get("ok").and_then(Value::as_bool) != Some(true) {
            players.clone_from_slice(&before);
            // Cached success still checks the original writer session.
            recover_for_state(self)?;
            return Ok(result);
        }
        if players
            .iter()
            .zip(&before)
            .any(|(player, old)| !same_identity(player, old))
        {
            players.clone_from_slice(&before);
            return Err(anyhow::anyhow!("Party transaction changed player identity").into());
        }
        for (account, player) in accounts.iter_mut().zip(players.iter()) {
            update_account_from_player(account, player);
        }
        // The worker performs the authority check once for the committed group;
        // extra Recover jobs here would break group commit into single writes.
        let write = self.commit_accounts_patch(accounts);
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
            return Err(PlayerTransactionError {
                published: true,
                error: anyhow::anyhow!(failure.error),
            });
        }
        Ok(result)
    }

    /// Stage offline saves alongside the supplied online players. Callers must
    /// hold all affected rooms; the closure must only touch these staged values.
    pub(crate) fn transact_players_accounts_state(
        &self,
        players: &mut [OnlinePlayer],
        mutate: impl FnOnce(
            &mut [OnlinePlayer],
            &mut std::collections::HashMap<String, Value>,
        ) -> (Value, bool),
    ) -> Result<Value, PlayerTransactionError> {
        self.transact_players_accounts_state_inner(players, true, mutate)
    }

    fn transact_players_accounts_state_inner(
        &self,
        players: &mut [OnlinePlayer],
        stage_offline_saves: bool,
        mutate: impl FnOnce(
            &mut [OnlinePlayer],
            &mut std::collections::HashMap<String, Value>,
        ) -> (Value, bool),
    ) -> Result<Value, PlayerTransactionError> {
        if !self.transaction_storage_ready() {
            return Err(anyhow::anyhow!("PostgreSQL player transactions are disabled").into());
        }
        let _guard = self
            .account_save_lock
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        let mut ids = std::collections::HashSet::new();
        if players
            .iter()
            .any(|p| !ids.insert(p.user_id.clone()) || !self.accounts.contains_key(&p.user_id))
        {
            return Err(anyhow::anyhow!("Party contains missing or duplicate accounts").into());
        }
        let before = players.to_vec();
        let mut accounts: Vec<AccountRecord> =
            self.accounts.iter().map(|a| a.value().clone()).collect();
        // Ordinary online-player commits cannot touch offline saves. Avoid
        // deep-cloning every registered account a second time for that path.
        let mut saves = if stage_offline_saves {
            accounts
                .iter()
                .map(|account| (account.user_id.clone(), account.save.clone()))
                .collect()
        } else {
            std::collections::HashMap::new()
        };
        let (result, changed) = mutate(players, &mut saves);
        if !changed || result.get("ok").and_then(Value::as_bool) != Some(true) {
            players.clone_from_slice(&before);
            // A cached/no-change response does not enter the commit worker,
            // so it must explicitly verify the original writer session.
            recover_for_state(self)?;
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
        for account in &mut accounts {
            if let Some(save) = saves.get(&account.user_id) {
                account.save = save.clone();
            }
        }
        for player in players.iter() {
            let Some(account) = accounts.iter_mut().find(|a| a.user_id == player.user_id) else {
                players.clone_from_slice(&before);
                return Err(anyhow::anyhow!("Party account disappeared before commit").into());
            };
            update_account_from_player(account, player);
        }
        // The SQL worker checks its exact writer session before every commit.
        // Moving this prepared snapshot avoids cloning every account again;
        // only an offline-save transaction needs copies to publish afterwards.
        let offline_updates = stage_offline_saves.then(|| {
            accounts
                .iter()
                .map(|account| (account.user_id.clone(), account.save.clone()))
                .collect::<Vec<_>>()
        });
        let write = self.commit_database_snapshot(accounts, None, None);
        if let Err(failure) = &write {
            if !failure.published {
                players.clone_from_slice(&before);
                return Err(
                    anyhow::anyhow!("Party transaction not committed: {}", failure.error).into(),
                );
            }
        }
        if let Some(offline_updates) = offline_updates {
            for (user_id, save) in offline_updates {
                if let Some(mut account) = self.accounts.get_mut(&user_id) {
                    account.save = save;
                }
            }
        }
        for player in players.iter() {
            if let Some(mut account) = self.accounts.get_mut(&player.user_id) {
                update_account_from_player(&mut account, player);
            }
        }
        if let Err(failure) = write {
            return Err(PlayerTransactionError {
                published: true,
                error: anyhow::anyhow!(failure.error),
            });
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
        self.transact_players_state(std::slice::from_mut(player), |players| {
            mutate(&mut players[0])
        })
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
        self.transact_player_documents(player, Vec::new(), mutate)
    }

    /// Persist admission/reward state and its server-wide ledger together.
    /// The caller holds the ledger lock and publishes it only after success.
    pub(crate) fn transact_player_document_state(
        &self,
        player: &mut OnlinePlayer,
        key: &str,
        value: &Value,
        mutate: impl FnOnce(&mut OnlinePlayer) -> (Value, bool),
    ) -> Result<Value, PlayerTransactionError> {
        self.transact_player_documents(player, vec![(key.to_owned(), value.clone())], mutate)
    }

    fn transact_player_documents(
        &self,
        player: &mut OnlinePlayer,
        documents: Vec<(String, Value)>,
        mutate: impl FnOnce(&mut OnlinePlayer) -> (Value, bool),
    ) -> Result<Value, PlayerTransactionError> {
        if documents.is_empty() {
            return self.transact_player_account(player, mutate);
        }
        if !self.transaction_storage_ready() {
            return Err(anyhow::anyhow!("PostgreSQL player transactions are disabled").into());
        }
        let _guard = self
            .account_save_lock
            .lock()
            .unwrap_or_else(|error| error.into_inner());
        recover_for_state(self)?;
        if !self.accounts.contains_key(&player.user_id) {
            return Err(anyhow::anyhow!("Cannot commit without an authenticated account").into());
        }
        let before = player.clone();
        let (result, changed) = mutate(player);
        if !changed || result.get("ok").and_then(Value::as_bool) != Some(true) {
            *player = before;
            return Ok(result);
        }
        if !same_identity(player, &before) {
            *player = before;
            return Err(anyhow::anyhow!("Player transaction changed player identity").into());
        }
        let prepared = (|| {
            let mut accounts: Vec<AccountRecord> =
                self.accounts.iter().map(|a| a.value().clone()).collect();
            let account = accounts
                .iter_mut()
                .find(|a| a.user_id == player.user_id)
                .context("Player account disappeared before commit")?;
            update_account_from_player(account, player);
            Ok::<_, anyhow::Error>(accounts)
        })();
        let accounts = match prepared {
            Ok(accounts) => accounts,
            Err(error) => {
                *player = before;
                return Err(error.into());
            }
        };
        let write = self.commit_database_snapshot_documents(accounts, None, None, documents);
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
            return Err(PlayerTransactionError {
                published: true,
                error: anyhow::anyhow!(failure.error),
            });
        }
        if let Err(error) = recover_for_state(self) {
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
        recover_for_state(self)?;
        anyhow::ensure!(
            self.accounts.contains_key(&player.user_id),
            "Cannot trade without an authenticated account"
        );

        let old_player = player.clone();
        let old_market: Vec<MarketListing> = self
            .market
            .iter()
            .map(|entry| entry.value().clone())
            .collect();
        let (result, changed) = mutate(player);
        if !changed || result.get("ok").and_then(Value::as_bool) != Some(true) {
            *player = old_player;
            restore_market(self, old_market);
            return Ok(result);
        }
        if !same_identity(player, &old_player) {
            *player = old_player;
            restore_market(self, old_market);
            anyhow::bail!("Market transaction changed player identity");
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
            let market = self
                .market
                .iter()
                .map(|entry| entry.value().clone())
                .collect();
            Ok::<_, anyhow::Error>((accounts, market))
        })();
        let (accounts, market) = match prepared {
            Ok(prepared) => prepared,
            Err(error) => {
                *player = old_player;
                restore_market(self, old_market);
                return Err(error);
            }
        };
        let write = self.commit_database_snapshot(accounts, Some(market), None);
        if let Err(failure) = &write {
            if !failure.published {
                *player = old_player;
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
            return Err(anyhow::anyhow!(failure.error));
        }

        // A synchronized journal is the commit record. Failure to materialize
        // it does not undo a committed trade; later writers fail closed until
        // they can recover it. The response receipt is in the durable journal.
        if let Err(error) = recover_for_state(self) {
            tracing::error!(%error, "Market trade committed in journal; snapshot recovery is pending");
        }
        Ok(result)
    }

    /// The caller holds market_lock and the player's room write lock. Resolve
    /// prior commits before the closure, including any cached receipt lookup.
    /// Both JSON journal and PostgreSQL snapshot commit these collections
    /// together, including the member's live sect affiliation.
    pub(crate) fn transact_sect_task(
        &self,
        player: &mut OnlinePlayer,
        mutate: impl FnOnce(&mut OnlinePlayer) -> (Value, bool),
    ) -> Result<Value, PlayerTransactionError> {
        self.transact_sect_accounts(player, |player, _| mutate(player))
    }

    /// Caller holds market_lock. Stage background sect credits and their
    /// receipts without making them spendable before the database commits.
    pub(crate) fn transact_sect_state(
        &self,
        mutate: impl FnOnce(&mut Vec<SectRecord>) -> (Value, bool),
    ) -> Result<Value, PlayerTransactionError> {
        self.transact_sect_documents(Vec::new(), mutate)
    }

    pub(crate) fn transact_sect_document_state(
        &self,
        key: &str,
        document: &Value,
        mutate: impl FnOnce(&mut Vec<SectRecord>) -> (Value, bool),
    ) -> Result<Value, PlayerTransactionError> {
        self.transact_sect_documents(vec![(key.to_owned(), document.clone())], mutate)
    }

    fn transact_sect_documents(
        &self,
        documents: Vec<(String, Value)>,
        mutate: impl FnOnce(&mut Vec<SectRecord>) -> (Value, bool),
    ) -> Result<Value, PlayerTransactionError> {
        let _guard = self
            .account_save_lock
            .lock()
            .unwrap_or_else(|error| error.into_inner());
        recover_for_state(self)?;
        let mut sects: Vec<SectRecord> = self
            .sects
            .iter()
            .map(|entry| entry.value().clone())
            .collect();
        let (result, changed) = mutate(&mut sects);
        if !changed || result.get("ok").and_then(Value::as_bool) != Some(true) {
            return Ok(result);
        }
        let mut ids = std::collections::HashSet::new();
        if sects
            .iter()
            .any(|sect| sect.id.is_empty() || !ids.insert(sect.id.clone()))
        {
            return Err(anyhow::anyhow!(
                "Sect transaction contains invalid or duplicate identities"
            )
            .into());
        }
        let accounts = self
            .accounts
            .iter()
            .map(|entry| entry.value().clone())
            .collect();
        let write =
            self.commit_database_snapshot_documents(accounts, None, Some(sects.clone()), documents);
        if let Err(failure) = &write {
            if !failure.published {
                return Err(anyhow::anyhow!(
                    "Sect transaction was not committed: {}",
                    failure.error
                )
                .into());
            }
        }
        self.sects.clear();
        for sect in sects {
            self.sects.insert(sect.id.clone(), sect);
        }
        if let Err(failure) = write {
            return Err(PlayerTransactionError {
                published: true,
                error: anyhow::anyhow!(failure.error),
            });
        }
        Ok(result)
    }

    /// Stage other members' saves with the acting player's save and the sect
    /// roster. The closure must leave the live account map untouched.
    pub(crate) fn transact_sect_accounts(
        &self,
        player: &mut OnlinePlayer,
        mutate: impl FnOnce(
            &mut OnlinePlayer,
            &mut std::collections::HashMap<String, Value>,
        ) -> (Value, bool),
    ) -> Result<Value, PlayerTransactionError> {
        if !self.transaction_storage_ready() {
            return Err(anyhow::anyhow!("PostgreSQL sect transactions are disabled").into());
        }
        let _guard = self
            .account_save_lock
            .lock()
            .unwrap_or_else(|error| error.into_inner());
        recover_for_state(self)?;
        if !self.accounts.contains_key(&player.user_id) {
            return Err(
                anyhow::anyhow!("Cannot mutate a sect without an authenticated account").into(),
            );
        }
        let old_player = player.clone();
        let mut accounts: Vec<AccountRecord> = self
            .accounts
            .iter()
            .map(|entry| entry.value().clone())
            .collect();
        let mut saves = accounts
            .iter()
            .map(|account| (account.user_id.clone(), account.save.clone()))
            .collect();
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
        let (result, changed) = mutate(player, &mut saves);
        if !changed || result.get("ok").and_then(Value::as_bool) != Some(true) {
            rollback(player);
            return Ok(result);
        }
        if !same_identity(player, &old_player) {
            rollback(player);
            return Err(anyhow::anyhow!("Sect transaction changed player identity").into());
        }
        let prepared = (|| {
            for account in &mut accounts {
                if let Some(save) = saves.get(&account.user_id) {
                    account.save = save.clone();
                }
            }
            let account = accounts
                .iter_mut()
                .find(|account| account.user_id == player.user_id)
                .context("Task account disappeared before commit")?;
            update_account_from_player(account, player);
            let sects = self
                .sects
                .iter()
                .map(|entry| entry.value().clone())
                .collect();
            Ok::<_, anyhow::Error>((accounts, sects))
        })();
        let (accounts, sects) = match prepared {
            Ok(prepared) => prepared,
            Err(error) => {
                rollback(player);
                return Err(error.into());
            }
        };
        let write = self.commit_database_snapshot(accounts.clone(), None, Some(sects));
        if let Err(failure) = &write {
            if !failure.published {
                rollback(player);
                return Err(anyhow::anyhow!(
                    "Sect transaction was not committed: {}",
                    failure.error
                )
                .into());
            }
        }
        // A published commit may survive a restart: retain the reward and its
        // receipt even when its directory fsync needs another attempt.
        for saved in accounts {
            if let Some(mut account) = self.accounts.get_mut(&saved.user_id) {
                account.save = saved.save;
                if account.user_id == player.user_id {
                    update_account_from_player(&mut account, player);
                }
            }
        }
        if let Err(failure) = write {
            return Err(PlayerTransactionError {
                published: true,
                error: anyhow::anyhow!(failure.error),
            });
        }
        if let Err(error) = recover_for_state(self) {
            tracing::error!(%error, "Sect task committed in journal; snapshot recovery is pending");
        }
        Ok(result)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state::test_support;
    use serde_json::json;

    fn fixture() -> (std::sync::Arc<AppState>, OnlinePlayer) {
        let state = test_support::state();
        let account =
            state.create_or_get_guest("sql-transactions", &crate::config::ServerConfig::default());
        let mut player = test_support::player(&state);
        player.user_id = account.user_id.clone();
        player.id = account.user_id;
        (state, player)
    }

    #[test]
    fn failed_sql_commit_rolls_back_player_and_preserves_current_credentials() {
        let (state, mut player) = fixture();
        let before = player.clone();
        state.accounts.get_mut(&player.user_id).unwrap().token = "rotated".into();
        state
            .runtime_documents
            .write()
            .unwrap()
            .insert("__test_fail_writes".into(), json!(true));
        let result = state.transact_player_state(&mut player, |p| {
            p.save["stones"] = json!(5);
            p.hp = 1.0;
            p.x = 900.0;
            (json!({"ok":true}), true)
        });
        assert!(result.is_err());
        assert_eq!(player.save, before.save);
        assert_eq!((player.hp, player.x), (before.hp, before.x));
        assert_eq!(
            state.accounts.get(&player.user_id).unwrap().token,
            "rotated"
        );
        assert_eq!(std::fs::read_dir(&state.data_dir).unwrap().count(), 0);
    }

    #[test]
    fn reward_receipt_commits_with_balance_and_replay_does_not_repeat_it() {
        let (state, mut player) = fixture();
        let before = player.save["stones"].as_i64().unwrap();
        for _ in 0..2 {
            state
                .transact_player_account(&mut player, |p| {
                    if p.save["flags"]["sqlOnce"] == true {
                        return (json!({"ok":true}), false);
                    }
                    p.save["stones"] = json!(p.save["stones"].as_i64().unwrap() + 100);
                    p.save["flags"]["sqlOnce"] = json!(true);
                    (json!({"ok":true}), true)
                })
                .unwrap();
        }
        assert_eq!(player.save["stones"], before + 100);
        assert_eq!(
            state.accounts.get(&player.user_id).unwrap().save,
            player.persisted_save()
        );
    }

    #[test]
    fn party_sql_failure_restores_every_member() {
        let (state, player) = fixture();
        let mut players = vec![player];
        let before = players[0].save.clone();
        state
            .runtime_documents
            .write()
            .unwrap()
            .insert("__test_fail_writes".into(), json!(true));
        assert!(state
            .transact_players_state(&mut players, |players| {
                players[0].save["stones"] = json!(0);
                (json!({"ok":true}), true)
            })
            .is_err());
        assert_eq!(players[0].save, before);
    }

    #[test]
    fn market_rejection_restores_all_player_fields_even_when_change_flag_is_false() {
        for changed in [false, true] {
            let (state, mut player) = fixture();
            let before = player.clone();
            let result = state
                .transact_market(&mut player, |player| {
                    player.save["stones"] = json!(0);
                    player.hp = 1.0;
                    player.x = 20.0;
                    player.appearance["name"] = json!("incorrect");
                    player.skill_ready_at.insert("skill".into(), 100);
                    (json!({"ok":false}), changed)
                })
                .unwrap();
            assert_eq!(result["ok"], false);
            assert_eq!(player.persisted_save(), before.persisted_save());
            assert_eq!(player.appearance, before.appearance);
            assert_eq!(player.x, before.x);
        }
    }

    #[test]
    fn every_single_player_transaction_rejects_identity_changes() {
        for kind in 0..4 {
            let (state, mut player) = fixture();
            let before = player.clone();
            let mutate = |player: &mut OnlinePlayer| {
                player.user_id = "other-account".into();
                player.save["stones"] = json!(0);
                (json!({"ok":true}), true)
            };
            let rejected = match kind {
                0 => state.transact_player_state(&mut player, mutate).is_err(),
                1 => state.transact_player_account(&mut player, mutate).is_err(),
                2 => state.transact_market(&mut player, mutate).is_err(),
                _ => state.transact_sect_task(&mut player, mutate).is_err(),
            };
            assert!(rejected);
            assert_eq!(player.user_id, before.user_id);
            assert_eq!(player.persisted_save(), before.persisted_save());
        }
    }

    #[test]
    fn ledger_and_player_commit_or_roll_back_together() {
        let (state, mut player) = fixture();
        state
            .save_runtime_document("admissions", &json!({"match":1}))
            .unwrap();
        let before = player.persisted_save();
        for (accounts_fail, document_fail) in [(true, false), (false, true)] {
            test_support::fail_writes(&state, accounts_fail);
            test_support::fail_document(&state, "admissions", document_fail);
            assert!(state
                .transact_player_document_state(
                    &mut player,
                    "admissions",
                    &json!({"match":2}),
                    |player| {
                        player.save["stones"] = json!(0);
                        (json!({"ok":true}), true)
                    }
                )
                .is_err());
            assert_eq!(player.persisted_save(), before);
            assert_eq!(
                state.runtime_document("admissions"),
                Some(json!({"match":1}))
            );
        }
        test_support::fail_writes(&state, false);
        test_support::fail_document(&state, "admissions", false);
        state
            .transact_player_document_state(
                &mut player,
                "admissions",
                &json!({"match":2}),
                |player| {
                    player.save["stones"] = json!(0);
                    (json!({"ok":true}), true)
                },
            )
            .unwrap();
        let restarted = test_support::restart(&state);
        assert_eq!(
            restarted.runtime_document("admissions"),
            Some(json!({"match":2}))
        );
        assert_eq!(
            restarted.accounts.get(&player.user_id).unwrap().save["stones"],
            0
        );
    }

    #[test]
    fn sect_member_save_updates_are_staged_until_commit() {
        let (state, mut player) = fixture();
        let other = state.create_or_get_guest("sect-member", &Default::default());
        let before = other.save.clone();
        test_support::fail_writes(&state, true);
        let change = |_: &mut OnlinePlayer,
                      saves: &mut std::collections::HashMap<String, Value>| {
            saves.get_mut(&other.user_id).unwrap()["flags"]["sect_ban_until"] = json!(123);
            (json!({"ok":true}), true)
        };
        assert!(state.transact_sect_accounts(&mut player, change).is_err());
        assert_eq!(state.accounts.get(&other.user_id).unwrap().save, before);
        test_support::fail_writes(&state, false);
        state.transact_sect_accounts(&mut player, change).unwrap();
        let restarted = test_support::restart(&state);
        assert_eq!(
            restarted.accounts.get(&other.user_id).unwrap().save["flags"]["sect_ban_until"],
            123
        );
    }
}
