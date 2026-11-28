//! One connection ceiling for every WebSocket entry point. The owned permit
//! covers the upgrade and the entire socket lifetime, including disconnect save.
use anyhow::{ensure, Context};
use std::ffi::OsStr;
use std::sync::{Arc, OnceLock};
use std::time::Duration;
use tokio::sync::{OwnedSemaphorePermit, Semaphore, TryAcquireError};

const DEFAULT_MAX_CONNECTIONS: usize = 512;
pub(crate) const HELLO_TIMEOUT: Duration = Duration::from_secs(10);

#[derive(Clone)]
pub(crate) struct Admission {
    permits: Arc<Semaphore>,
}

fn parse_limit(raw: Option<&OsStr>) -> anyhow::Result<usize> {
    let Some(raw) = raw else {
        return Ok(DEFAULT_MAX_CONNECTIONS);
    };
    let value = raw
        .to_str()
        .context("WS_MAX_CONNECTIONS must be an integer from 1 to 10000")?;
    ensure!(
        !value.is_empty() && value.bytes().all(|b| b.is_ascii_digit()),
        "WS_MAX_CONNECTIONS must be an integer from 1 to 10000"
    );
    let limit = value
        .parse::<usize>()
        .context("WS_MAX_CONNECTIONS must be an integer from 1 to 10000")?;
    ensure!(
        (1..=10_000).contains(&limit),
        "WS_MAX_CONNECTIONS must be an integer from 1 to 10000"
    );
    Ok(limit)
}

fn parse_limit_for_environment(
    app_env: Option<&str>,
    raw: Option<&OsStr>,
) -> anyhow::Result<usize> {
    if matches!(app_env, Some("staging" | "production")) && raw.is_none() {
        anyhow::bail!("APP_ENV=production requires an explicit WS_MAX_CONNECTIONS admission ceiling measured for this deployment");
    }
    parse_limit(raw)
}

impl Admission {
    fn new(limit: usize) -> Self {
        Self {
            permits: Arc::new(Semaphore::new(limit)),
        }
    }

    pub(crate) fn from_environment() -> anyhow::Result<Self> {
        let app_env = std::env::var("APP_ENV").ok();
        let raw = std::env::var_os("WS_MAX_CONNECTIONS");
        Ok(Self::new(parse_limit_for_environment(
            app_env.as_deref(),
            raw.as_deref(),
        )?))
    }

    /// Standalone routers used by tests and embedders still share one ceiling.
    /// The production router always supplies its validated environment pool.
    pub(crate) fn shared_default() -> Self {
        static DEFAULT: OnceLock<Admission> = OnceLock::new();
        DEFAULT
            .get_or_init(|| Self::new(DEFAULT_MAX_CONNECTIONS))
            .clone()
    }

    pub(crate) fn try_acquire(&self) -> Result<OwnedSemaphorePermit, TryAcquireError> {
        self.permits.clone().try_acquire_owned()
    }
}

#[cfg(test)]
#[path = "ws_admission_tests.rs"]
mod tests;
