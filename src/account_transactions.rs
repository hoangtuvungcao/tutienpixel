//! Publish credentials and account creation after the SQL transaction commits.
use super::{market_persistence, AccountRecord, AppState};

#[derive(Debug)]
pub(crate) enum AccountCommitError {
    Conflict,
    Stale,
    DeletionBlocked(&'static str),
    AccountOnline,
    RoomFull,
    Storage { published: bool, error: String },
}

impl AccountCommitError {
    fn storage(error: impl std::fmt::Display) -> Self {
        Self::Storage {
            published: false,
            error: error.to_string(),
        }
    }

    pub(crate) fn published(&self) -> bool {
        matches!(
            self,
            Self::Storage {
                published: true,
                ..
            }
        )
    }
}

impl AppState {
    /// Session admission and account removal share the persistence barrier.
    /// A socket authenticated before a deletion must not publish a session
    /// after the account has been removed from the durable snapshot.
    #[cfg(test)]
    pub(crate) fn claim_authenticated_session(
        &self,
        user_id: &str,
        token: &str,
        session_id: &str,
    ) -> bool {
        self.claim_authenticated_session_snapshot(user_id, token, session_id)
            .is_some()
    }

    /// Capture the save under the same barrier that publishes session
    /// ownership, after all previously committed offline rewards and writes.
    pub(crate) fn claim_authenticated_session_snapshot(
        &self,
        user_id: &str,
        token: &str,
        session_id: &str,
    ) -> Option<AccountRecord> {
        let _guard = self.account_save_lock.lock_accounts([user_id]);
        let account = self
            .accounts
            .get(user_id)
            .filter(|account| account.token == token)
            .map(|account| account.value().clone())?;
        match self.active_sessions.entry(user_id.to_owned()) {
            dashmap::mapref::entry::Entry::Vacant(entry) => {
                entry.insert(session_id.to_owned());
                Some(account)
            }
            dashmap::mapref::entry::Entry::Occupied(_) => None,
        }
    }

    fn write_account_snapshot(&self, accounts: &[AccountRecord]) -> Result<(), AccountCommitError> {
        self.commit_database_snapshot(accounts.to_vec(), None, None)
            .map_err(|failure| AccountCommitError::Storage {
                published: failure.published,
                error: failure.error.to_string(),
            })
    }

    fn mirror_account_snapshot(&self, accounts: Vec<AccountRecord>) {
        if let Some(tx) = &self.account_persist_tx {
            tx.send_modify(|pending| *pending = (pending.0.saturating_add(1), accounts));
        }
    }

    pub(crate) fn insert_account_durable(
        &self,
        account: AccountRecord,
    ) -> Result<(), AccountCommitError> {
        let _guard = self
            .account_save_lock
            .lock()
            .unwrap_or_else(|error| error.into_inner());
        market_persistence::recover_for_state(self).map_err(AccountCommitError::storage)?;
        let username_key = account.username.to_lowercase();
        if self.username_index.contains_key(&username_key)
            || self.accounts.contains_key(&account.user_id)
        {
            return Err(AccountCommitError::Conflict);
        }
        let mut snapshot: Vec<_> = self
            .accounts
            .iter()
            .map(|entry| entry.value().clone())
            .collect();
        if snapshot.iter().any(|saved| {
            saved.username.to_lowercase() == username_key || saved.token == account.token
        }) {
            return Err(AccountCommitError::Conflict);
        }
        snapshot.push(account.clone());
        let write = self.write_account_snapshot(&snapshot);
        if write.as_ref().is_err_and(|error| !error.published()) {
            return write;
        }
        self.username_index
            .insert(username_key, account.user_id.clone());
        self.token_index
            .insert(account.token.clone(), account.user_id.clone());
        self.accounts.insert(account.user_id.clone(), account);
        self.mirror_account_snapshot(snapshot);
        write
    }

    pub(crate) fn update_account_durable<R>(
        &self,
        user_id: &str,
        mutate: impl FnOnce(&mut AccountRecord) -> Result<R, AccountCommitError>,
    ) -> Result<R, AccountCommitError> {
        let _guard = self
            .account_save_lock
            .lock()
            .unwrap_or_else(|error| error.into_inner());
        market_persistence::recover_for_state(self).map_err(AccountCommitError::storage)?;
        // Collect before locking the target shard: iterating DashMap while
        // holding one of its write guards would deadlock on that shard.
        let mut snapshot: Vec<_> = self
            .accounts
            .iter()
            .map(|entry| entry.value().clone())
            .collect();
        let mut current = self
            .accounts
            .get_mut(user_id)
            .ok_or(AccountCommitError::Stale)?;
        let mut candidate = current.clone();
        let result = mutate(&mut candidate)?;
        if snapshot
            .iter()
            .any(|saved| saved.user_id != user_id && saved.token == candidate.token)
        {
            return Err(AccountCommitError::Conflict);
        }
        if candidate.linked_email_verified
            && snapshot.iter().any(|saved| {
                saved.user_id != user_id
                    && saved.linked_email_verified
                    && saved.linked_email == candidate.linked_email
            })
        {
            return Err(AccountCommitError::Conflict);
        }
        if candidate.user_id != current.user_id || candidate.username != current.username {
            return Err(AccountCommitError::Stale);
        }
        snapshot.retain(|saved| saved.user_id != user_id);
        snapshot.push(candidate.clone());
        let write = self.write_account_snapshot(&snapshot);
        if let Err(error) = &write {
            if !error.published() {
                return Err(write.unwrap_err());
            }
        }
        let previous_token = current.token.clone();
        let token = candidate.token.clone();
        *current = candidate;
        drop(current);
        if previous_token != token {
            self.token_index.remove(&previous_token);
            self.token_index.insert(token, user_id.to_owned());
        }
        self.mirror_account_snapshot(snapshot);
        write.map(|()| result)
    }

    /// Caller serializes market activity. Active sessions must have disconnected
    /// before removal so no in-flight room admission or transfer can outlive it.
    /// The complete removal is published with guild membership and escrow.
    pub(crate) fn delete_account_durable(
        &self,
        user_id: &str,
        token: &str,
    ) -> Result<(), AccountCommitError> {
        self.delete_account_durable_inner(user_id, token, None)
    }

    pub(crate) fn delete_verified_account_durable(
        &self,
        expected: &AccountRecord,
    ) -> Result<(), AccountCommitError> {
        self.delete_account_durable_inner(&expected.user_id, &expected.token, Some(expected))
    }

    fn delete_account_durable_inner(
        &self,
        user_id: &str,
        token: &str,
        expected: Option<&AccountRecord>,
    ) -> Result<(), AccountCommitError> {
        // Tournament publication takes its mutex before the persistence
        // barrier. Keep that same lock order and fail promptly if a tick is
        // publishing, rather than waiting while holding the account barrier.
        let tournament = self.tournament.try_lock().map_err(|_| {
            AccountCommitError::DeletionBlocked(
                "Đại Hội đang cập nhật kết quả; hãy thử xóa tài khoản lại sau.",
            )
        })?;
        let _guard = self
            .account_save_lock
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        market_persistence::recover_for_state(self).map_err(AccountCommitError::storage)?;
        let current = self
            .accounts
            .get(user_id)
            .filter(|a| a.token == token)
            .map(|a| a.value().clone())
            .ok_or(AccountCommitError::Stale)?;
        if expected.is_some_and(|expected| {
            current.guest != expected.guest
                || current.password_hash != expected.password_hash
                || (current.guest && current.appearance["name"] != expected.appearance["name"])
        }) {
            return Err(AccountCommitError::Stale);
        }
        // All conditions are checked at the commit boundary, after both the
        // market and persistence locks. Earlier HTTP checks can become stale
        // while password verification or another gameplay mutation is running.
        if self.active_sessions.contains_key(user_id) || self.online_users.contains_key(user_id) {
            return Err(AccountCommitError::AccountOnline);
        }
        if tournament.blocks_account_deletion(user_id) {
            return Err(AccountCommitError::DeletionBlocked(
                "Hãy rút khỏi Đại Hội hoặc chờ nhận đủ phần thưởng trước khi xóa tài khoản.",
            ));
        }
        if self
            .sects
            .iter()
            .any(|sect| sect.chu_id == user_id && sect.thanh_vien.len() > 1)
        {
            return Err(AccountCommitError::DeletionBlocked(
                "Hãy chuyển chức Tông Chủ hoặc giải tán tông môn trước khi xóa tài khoản.",
            ));
        }
        if self.market.iter().any(|listing| {
            listing.auction.as_ref().is_some_and(|lot| {
                lot["refunds"][user_id].as_i64().is_some_and(|n| n > 0)
                    || (lot["top"]["uid"].as_str() == Some(user_id)
                        && lot["winner_claimed"] != true)
            })
        }) {
            return Err(AccountCommitError::DeletionBlocked(
                "Hãy nhận hoặc chờ kết thúc các phiên đấu giá trước khi xóa tài khoản.",
            ));
        }
        let accounts: Vec<_> = self
            .accounts
            .iter()
            .filter(|a| a.user_id != user_id)
            .map(|a| a.value().clone())
            .collect();
        let market: Vec<_> = self
            .market
            .iter()
            .filter(|a| a.seller_id != user_id)
            .map(|a| a.value().clone())
            .collect();
        let sects: Vec<_> = self
            .sects
            .iter()
            .filter(|s| s.chu_id != user_id)
            .map(|s| {
                let mut sect = s.value().clone();
                sect.thanh_vien
                    .retain(|m| m["id"].as_str() != Some(user_id));
                sect.don_xin.retain(|m| m["id"].as_str() != Some(user_id));
                sect
            })
            .collect();
        // Preserve closed fishing placements before this account disappears.
        // The immutable table and account removal share this SQL transaction.
        let now = AppState::now_ms();
        let mut documents: Vec<(String, serde_json::Value)> =
            crate::systems::inventory::fishing_weekly_deletion_document(self, &current.save, now)
                .map_err(AccountCommitError::storage)?
                .into_iter()
                .collect();
        documents.extend(
            crate::systems::social_activities::ranking_deletion_document(self, now)
                .map_err(AccountCommitError::storage)?,
        );
        let write = self
            .commit_database_snapshot_documents(
                accounts,
                Some(market.clone()),
                Some(sects.clone()),
                documents,
            )
            .map_err(|failure| AccountCommitError::Storage {
                published: failure.published,
                error: failure.error.to_string(),
            });
        if write.as_ref().is_err_and(|e| !e.published()) {
            return write;
        }
        self.accounts.remove(user_id);
        self.username_index.remove(&current.username.to_lowercase());
        self.token_index.remove(token);
        self.market.clear();
        for listing in market {
            self.market.insert(listing.id.clone(), listing);
        }
        self.sects.clear();
        for sect in sects {
            self.sects.insert(sect.id.clone(), sect);
        }
        write
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state::{test_support, MarketListing, SectRecord};
    use serde_json::json;

    fn account(state: &AppState) -> AccountRecord {
        state.create_or_get_guest("delete-race", &Default::default())
    }

    fn listing(state: &AppState, id: &str, auction: serde_json::Value) {
        state.market.insert(
            id.into(),
            MarketListing {
                id: id.into(),
                seller_id: "system:public-auction".into(),
                seller_name: "Auction".into(),
                item_id: "linh_ngu".into(),
                qty: 1,
                price: 100,
                created_at: 1,
                sold: false,
                claimed: false,
                auction: Some(auction),
            },
        );
    }

    #[test]
    fn account_deletion_rechecks_sect_and_auction_obligations_at_commit() {
        let state = test_support::state();
        let account = account(&state);
        state.sects.insert(
            "sect".into(),
            SectRecord {
                id: "sect".into(),
                ten: "Sect".into(),
                phe: "chinh".into(),
                chu_id: account.user_id.clone(),
                chu_ten: account.username.clone(),
                cap: 1,
                quy: 1000,
                thong_bao: String::new(),
                co: json!({}),
                thanh_vien: vec![json!({"id":account.user_id}), json!({"id":"other"})],
                don_xin: Vec::new(),
            },
        );
        assert!(matches!(
            state.delete_verified_account_durable(&account),
            Err(AccountCommitError::DeletionBlocked(_))
        ));
        assert!(state.accounts.contains_key(&account.user_id));
        state.sects.clear();
        for auction in [
            json!({"refunds":{account.user_id.clone():100}}),
            json!({"top":{"uid":account.user_id},"winner_claimed":false}),
        ] {
            listing(&state, "pending", auction);
            assert!(matches!(
                state.delete_verified_account_durable(&account),
                Err(AccountCommitError::DeletionBlocked(_))
            ));
            assert!(state.accounts.contains_key(&account.user_id));
        }
        // A settled historical receipt or a partial ID match holds no value.
        state.market.clear();
        listing(
            &state,
            "settled",
            json!({"top":{"uid":account.user_id},
            "winner_claimed":true,"refunds":{},"recent":[{"uid":account.user_id}]}),
        );
        listing(
            &state,
            "unrelated",
            json!({"top":{"uid":format!("{}-other",account.user_id)}}),
        );
        state.delete_verified_account_durable(&account).unwrap();
        assert!(!state.accounts.contains_key(&account.user_id));
        assert_eq!(state.market.len(), 2);
    }

    #[test]
    fn stale_deletion_confirmation_and_failed_storage_preserve_account() {
        let state = test_support::state();
        let account = account(&state);
        state
            .accounts
            .get_mut(&account.user_id)
            .unwrap()
            .password_hash = "new-credential".into();
        assert!(matches!(
            state.delete_verified_account_durable(&account),
            Err(AccountCommitError::Stale)
        ));
        let current = state
            .accounts
            .get(&account.user_id)
            .unwrap()
            .value()
            .clone();
        test_support::fail_writes(&state, true);
        assert!(matches!(
            state.delete_verified_account_durable(&current),
            Err(AccountCommitError::Storage {
                published: false,
                ..
            })
        ));
        assert!(state.accounts.contains_key(&account.user_id));
        assert!(state.token_index.contains_key(&account.token));
        test_support::fail_writes(&state, false);
        state.delete_verified_account_durable(&current).unwrap();
        assert!(!state.accounts.contains_key(&account.user_id));
    }

    #[test]
    fn account_deletion_retries_while_tournament_publication_is_locked() {
        let state = test_support::state();
        let account = account(&state);
        let publication = state.tournament.try_lock().unwrap();
        assert!(matches!(
            state.delete_verified_account_durable(&account),
            Err(AccountCommitError::DeletionBlocked(_))
        ));
        assert!(state.accounts.contains_key(&account.user_id));
        assert!(state.token_index.contains_key(&account.token));
        drop(publication);
        state.delete_verified_account_durable(&account).unwrap();
        assert!(!state.accounts.contains_key(&account.user_id));
    }

    #[test]
    fn session_admission_and_deletion_have_one_serial_commit_order() {
        for _ in 0..24 {
            let state = test_support::state();
            let account = account(&state);
            let barrier = std::sync::Arc::new(std::sync::Barrier::new(3));
            let join = {
                let state = state.clone();
                let account = account.clone();
                let barrier = barrier.clone();
                std::thread::spawn(move || {
                    barrier.wait();
                    state.claim_authenticated_session(&account.user_id, &account.token, "joining")
                })
            };
            let deletion = {
                let state = state.clone();
                let account = account.clone();
                let barrier = barrier.clone();
                std::thread::spawn(move || {
                    barrier.wait();
                    state.delete_verified_account_durable(&account)
                })
            };
            barrier.wait();
            let admitted = join.join().unwrap();
            let deleted = deletion.join().unwrap();
            if admitted {
                assert!(matches!(deleted, Err(AccountCommitError::AccountOnline)));
                assert!(state.accounts.contains_key(&account.user_id));
                state.active_sessions.remove(&account.user_id);
                state.delete_verified_account_durable(&account).unwrap();
            } else {
                assert!(deleted.is_ok());
            }
            assert!(!state.accounts.contains_key(&account.user_id));
            assert!(!state.active_sessions.contains_key(&account.user_id));
            assert!(!state.claim_authenticated_session(&account.user_id, &account.token, "late"));
        }
    }
}
