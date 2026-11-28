//! Publish credentials and account creation after the SQL transaction commits.
use super::{market_persistence, AccountRecord, AppState};

#[derive(Debug)]
pub(crate) enum AccountCommitError {
    Conflict,
    Stale,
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

    /// Caller serializes market activity and locks the account's online room.
    /// The complete removal is published with guild membership and escrow.
    pub(crate) fn delete_account_durable(
        &self,
        user_id: &str,
        token: &str,
    ) -> Result<(), AccountCommitError> {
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
        let write = self
            .commit_database_snapshot(accounts, Some(market.clone()), Some(sects.clone()))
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
