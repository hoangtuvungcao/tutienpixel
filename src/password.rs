use argon2::{
    password_hash::{rand_core::OsRng, PasswordHash, PasswordHasher, PasswordVerifier, SaltString},
    Argon2,
};
use sha2::{Digest, Sha256};
use std::sync::{Arc, OnceLock};
use tokio::sync::Semaphore;

// Argon2 deliberately reserves substantial memory and CPU. Bound jobs before
// starting a blocking thread so a burst of signups/logins cannot exhaust a
// small VPS or create hundreds of competing password workers.
const MAX_PASSWORD_JOBS: usize = 2;

async fn password_job<T: Send + 'static>(
    job: impl FnOnce() -> T + Send + 'static,
) -> anyhow::Result<T> {
    static JOBS: OnceLock<Arc<Semaphore>> = OnceLock::new();
    let permit = JOBS
        .get_or_init(|| Arc::new(Semaphore::new(MAX_PASSWORD_JOBS)))
        .clone()
        .acquire_owned()
        .await?;
    Ok(tokio::task::spawn_blocking(move || {
        // The blocking job owns its permit even if its HTTP request is dropped.
        let _permit = permit;
        job()
    })
    .await?)
}

pub fn valid_password(password: &str) -> bool {
    (6..=256).contains(&password.len())
}

pub async fn hash_password(password: &str) -> anyhow::Result<String> {
    let password = password.to_owned();
    password_job(move || {
        Argon2::default()
            .hash_password(password.as_bytes(), &SaltString::generate(&mut OsRng))
            .map(|hash| hash.to_string())
            .map_err(|error| anyhow::anyhow!("Password hashing failed: {error}"))
    })
    .await?
}

pub async fn verify_password(password: &str, stored: &str) -> bool {
    if password.len() > 256 || stored == "guest" || stored.is_empty() {
        return false;
    }
    let password = password.to_owned();
    let stored = stored.to_owned();
    password_job(move || {
        if stored.starts_with("$argon2id$") {
            return PasswordHash::new(&stored)
                .map(|hash| {
                    Argon2::default()
                        .verify_password(password.as_bytes(), &hash)
                        .is_ok()
                })
                .unwrap_or(false);
        }
        // Upgrade the previous SHA-256 format only after proving the password.
        stored.len() == 64 && stored == hex::encode(Sha256::digest(password.as_bytes()))
    })
    .await
    .unwrap_or(false)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn salted_passwords_and_legacy_migration() {
        let a = hash_password("valid-password").await.unwrap();
        let b = hash_password("valid-password").await.unwrap();
        assert_ne!(a, b);
        assert!(verify_password("valid-password", &a).await);
        assert!(!verify_password("wrong-password", &a).await);
        let old = hex::encode(Sha256::digest(b"old-password"));
        assert!(verify_password("old-password", &old).await);
        assert!(!verify_password("anything", "guest").await);
    }

    #[tokio::test]
    async fn password_bursts_bound_cpu_workers_and_release_permits() {
        use std::sync::atomic::{AtomicUsize, Ordering};
        let running = Arc::new(AtomicUsize::new(0));
        let high_water = Arc::new(AtomicUsize::new(0));
        let mut jobs = Vec::new();
        for _ in 0..12 {
            let running = running.clone();
            let high_water = high_water.clone();
            jobs.push(tokio::spawn(password_job(move || {
                let active = running.fetch_add(1, Ordering::SeqCst) + 1;
                high_water.fetch_max(active, Ordering::SeqCst);
                std::thread::sleep(std::time::Duration::from_millis(20));
                running.fetch_sub(1, Ordering::SeqCst);
                7
            })));
        }
        for job in jobs {
            assert_eq!(job.await.unwrap().unwrap(), 7);
        }
        assert_eq!(running.load(Ordering::SeqCst), 0);
        assert!(high_water.load(Ordering::SeqCst) <= MAX_PASSWORD_JOBS);
        assert_eq!(password_job(|| 9).await.unwrap(), 9);
    }
}
