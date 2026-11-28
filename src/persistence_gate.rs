//! Serialize full-world snapshots against concurrent, account-scoped writes.
//!
//! A patch keeps both its shared barrier and sorted account stripes until SQL
//! acknowledgement AND canonical cache publication. A legacy snapshot takes
//! the exclusive barrier, so it cannot capture or publish an older account
//! between those two operations. Stripes keep memory bounded by a constant.
use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};
use std::sync::{LockResult, Mutex, MutexGuard, RwLock, RwLockReadGuard, RwLockWriteGuard};

const ACCOUNT_STRIPES: usize = 256;

/// Synchronous transaction APIs also serve non-async callers and current-thread
/// tests. Only a multi-thread Tokio runtime can yield its worker with
/// block_in_place; there the replacement worker keeps sockets/timers running.
pub(crate) fn blocking<R>(work: impl FnOnce() -> R) -> R {
    let multithread = tokio::runtime::Handle::try_current()
        .map(|handle| handle.runtime_flavor() == tokio::runtime::RuntimeFlavor::MultiThread)
        .unwrap_or(false);
    if multithread {
        tokio::task::block_in_place(work)
    } else {
        work()
    }
}

pub(crate) struct PersistenceGate {
    barrier: RwLock<()>,
    accounts: [Mutex<()>; ACCOUNT_STRIPES],
}

pub(crate) struct AccountGuards<'a> {
    // Drop account guards before allowing a full snapshot through the barrier.
    _accounts: Vec<MutexGuard<'a, ()>>,
    _barrier: RwLockReadGuard<'a, ()>,
}

fn stripe(user_id: &str) -> usize {
    let mut hasher = DefaultHasher::new();
    user_id.hash(&mut hasher);
    (hasher.finish() as usize) % ACCOUNT_STRIPES
}

impl PersistenceGate {
    pub(crate) fn new() -> Self {
        Self {
            barrier: RwLock::new(()),
            accounts: std::array::from_fn(|_| Mutex::new(())),
        }
    }

    /// Existing credential, market, sect, deletion and offline/full snapshot
    /// paths retain the same exclusive `.lock()` contract.
    pub(crate) fn lock(&self) -> LockResult<RwLockWriteGuard<'_, ()>> {
        blocking(|| self.barrier.write())
    }

    pub(crate) fn lock_accounts<'a, 'u>(
        &'a self,
        users: impl IntoIterator<Item = &'u str>,
    ) -> AccountGuards<'a> {
        let mut stripes: Vec<_> = users.into_iter().map(stripe).collect();
        stripes.sort_unstable();
        stripes.dedup();
        let barrier = blocking(|| self.barrier.read()).unwrap_or_else(|error| error.into_inner());
        let accounts = stripes
            .into_iter()
            .map(|index| {
                blocking(|| self.accounts[index].lock())
                    .unwrap_or_else(|error| error.into_inner())
            })
            .collect();
        AccountGuards {
            _accounts: accounts,
            _barrier: barrier,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn patch_excludes_legacy_snapshot_until_publication() {
        let gate = PersistenceGate::new();
        let patch = gate.lock_accounts(["alice"]);
        assert!(gate.barrier.try_write().is_err());
        assert!(gate.accounts[stripe("alice")].try_lock().is_err());
        drop(patch);
        assert!(gate.barrier.try_write().is_ok());
        assert!(gate.accounts[stripe("alice")].try_lock().is_ok());
    }

    #[test]
    fn disjoint_accounts_can_commit_together_and_repeated_stripes_are_deduplicated() {
        let gate = PersistenceGate::new();
        let other = (0..1000)
            .map(|n| format!("other-{n}"))
            .find(|id| stripe(id) != stripe("alice"))
            .unwrap();
        let first = gate.lock_accounts(["alice", "alice"]);
        let second = gate.lock_accounts([other.as_str()]);
        assert_eq!(first._accounts.len(), 1);
        assert_eq!(second._accounts.len(), 1);
        assert!(gate.barrier.try_write().is_err());
    }

    #[tokio::test]
    async fn blocking_helper_also_supports_current_thread_runtime() {
        assert_eq!(blocking(|| 42), 42);
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn blocking_helper_keeps_multithread_runtime_available() {
        let gate = PersistenceGate::new();
        assert_eq!(blocking(|| 42), 42);
        drop(gate.lock_accounts(["alice"]));
        drop(gate.lock().unwrap());
    }
}
