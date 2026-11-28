//! Rare combat settlements can change online/offline characters, a guild's
//! treasury, and the shared instance journal in the same SQL transaction.
use super::{recover_for_state, same_identity, update_account_from_player, PlayerTransactionError};
use crate::state::{AccountRecord, AppState, OnlinePlayer, SectRecord};
use serde_json::{json, Value};
use std::collections::{HashMap, HashSet};

impl AppState {
    /// The caller holds its affected room. A caller changing guilds must also
    /// hold market_lock, acquired with try_lock before entering this function
    /// to preserve the usual market-before-room order without waiting on it.
    /// The closure only changes staged values and returns journal documents.
    pub(crate) fn transact_combat_accounts_state(
        &self,
        players: &mut [OnlinePlayer],
        mutate: impl FnOnce(
            &mut [OnlinePlayer],
            &mut HashMap<String, Value>,
            &mut Vec<SectRecord>,
        ) -> anyhow::Result<Vec<(String, Value)>>,
    ) -> Result<Value, PlayerTransactionError> {
        if !self.transaction_storage_ready() {
            return Err(anyhow::anyhow!("Combat transaction writer is unavailable").into());
        }
        let _guard = self
            .account_save_lock
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        recover_for_state(self)?;
        let mut identities = HashSet::new();
        if players.iter().any(|player| {
            !identities.insert(player.user_id.clone())
                || !self.accounts.contains_key(&player.user_id)
        }) {
            return Err(anyhow::anyhow!("Combat contains missing or duplicate accounts").into());
        }
        let before = players.to_vec();
        let mut accounts: Vec<AccountRecord> = self
            .accounts
            .iter()
            .map(|entry| entry.value().clone())
            .collect();
        let mut saves = accounts
            .iter()
            .map(|account| (account.user_id.clone(), account.save.clone()))
            .collect();
        let mut sects: Vec<SectRecord> = self
            .sects
            .iter()
            .map(|entry| entry.value().clone())
            .collect();
        let documents = match mutate(players, &mut saves, &mut sects) {
            Ok(documents) => documents,
            Err(error) => {
                players.clone_from_slice(&before);
                return Err(error.into());
            }
        };
        let mut sect_ids = HashSet::new();
        if players
            .iter()
            .zip(&before)
            .any(|(p, old)| !same_identity(p, old))
            || sects
                .iter()
                .any(|s| s.id.is_empty() || !sect_ids.insert(s.id.clone()))
        {
            players.clone_from_slice(&before);
            return Err(anyhow::anyhow!("Combat settlement changed an identity").into());
        }
        for account in &mut accounts {
            if let Some(save) = saves.get(&account.user_id) {
                account.save = save.clone();
            }
            if let Some(player) = players.iter().find(|p| p.user_id == account.user_id) {
                update_account_from_player(account, player);
            }
        }
        let write = self.commit_database_snapshot_documents(
            accounts.clone(),
            None,
            Some(sects.clone()),
            documents,
        );
        if let Err(failure) = &write {
            if !failure.published {
                players.clone_from_slice(&before);
                return Err(
                    anyhow::anyhow!("Combat settlement not committed: {}", failure.error).into(),
                );
            }
        }
        // Once published, keep the canonical receipt even if the worker must
        // still confirm its acknowledgement. CombatDraft holds its packets.
        for saved in accounts {
            if let Some(mut account) = self.accounts.get_mut(&saved.user_id) {
                account.save = saved.save;
                if let Some(player) = players.iter().find(|p| p.user_id == account.user_id) {
                    update_account_from_player(&mut account, player);
                }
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
        Ok(json!({"ok":true}))
    }
}
