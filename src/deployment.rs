use anyhow::{bail, ensure, Context, Result};
use axum::http::HeaderValue;
use tower_http::cors::{AllowOrigin, Any, CorsLayer};

/// Validate the credentials and explicit origins used for public deployments.
pub fn validate(
    app_env: Option<&str>,
    database_url: Option<&str>,
    admin_token: Option<&str>,
    cors_allowed_origins: Option<&str>,
) -> Result<()> {
    match app_env.unwrap_or("development") {
        "development" | "test" => Ok(()),
        "staging" | "production" => {
            let database_url = database_url
                .filter(|value| !value.trim().is_empty())
                .context("APP_ENV=production requires DATABASE_URL pointing to PostgreSQL")?;
            let database = reqwest::Url::parse(database_url)
                .context("DATABASE_URL must be a valid PostgreSQL URL")?;
            ensure!(
                matches!(database.scheme(), "postgres" | "postgresql")
                    && database.host_str().is_some(),
                "DATABASE_URL must be a valid PostgreSQL URL"
            );
            ensure!(
                admin_token.is_some_and(|value| value.trim().len() >= 32),
                "APP_ENV=production requires ADMIN_TOKEN of at least 32 non-whitespace bytes"
            );
            let origins = parse_production_origins(cors_allowed_origins)?;
            ensure!(
                !origins.is_empty(),
                "CORS_ALLOWED_ORIGINS must list at least one HTTPS origin in production"
            );
            Ok(())
        }
        other => bail!("Unsupported APP_ENV={other:?}; use development, test, or production"),
    }
}

pub fn cors_layer(app_env: Option<&str>, cors_allowed_origins: Option<&str>) -> Result<CorsLayer> {
    if matches!(app_env.unwrap_or("development"), "staging" | "production") {
        let origins = parse_production_origins(cors_allowed_origins)?;
        ensure!(
            !origins.is_empty(),
            "CORS_ALLOWED_ORIGINS must list at least one HTTPS origin in production"
        );
        Ok(CorsLayer::new()
            .allow_origin(AllowOrigin::list(origins))
            .allow_methods(Any)
            .allow_headers(Any))
    } else {
        Ok(CorsLayer::new()
            .allow_origin(Any)
            .allow_methods(Any)
            .allow_headers(Any))
    }
}

fn parse_production_origins(raw: Option<&str>) -> Result<Vec<HeaderValue>> {
    raw.unwrap_or_default()
        .split(',')
        .map(str::trim)
        .filter(|origin| !origin.is_empty())
        .map(|origin| {
            let parsed =
                reqwest::Url::parse(origin).context("Invalid value in CORS_ALLOWED_ORIGINS")?;
            ensure!(
                parsed.scheme() == "https",
                "Production CORS origins must use HTTPS"
            );
            ensure!(
                parsed.host_str().is_some(),
                "Production CORS origins must have a host"
            );
            ensure!(
                parsed.username().is_empty() && parsed.password().is_none(),
                "Production CORS origins cannot contain credentials"
            );
            ensure!(
                parsed.path() == "/" && parsed.query().is_none() && parsed.fragment().is_none(),
                "CORS_ALLOWED_ORIGINS entries must be origins, not URLs with paths or query strings"
            );
            HeaderValue::from_str(&parsed.origin().ascii_serialization())
                .context("Invalid value in CORS_ALLOWED_ORIGINS")
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::validate;

    #[test]
    fn local_modes_do_not_require_production_services() {
        assert!(validate(None, None, None, None).is_ok());
        assert!(validate(Some("test"), None, None, None).is_ok());
    }

    #[test]
    fn production_requires_database_and_admin_secret() {
        let secret = "a".repeat(32);
        assert!(validate(
            Some("production"),
            None,
            Some(&secret),
            Some("https://game.example")
        )
        .is_err());
        assert!(validate(
            Some("production"),
            Some("postgres://db"),
            Some("short"),
            Some("https://game.example")
        )
        .is_err());
        assert!(validate(
            Some("production"),
            Some("postgres://db"),
            Some(&secret),
            Some("https://game.example")
        )
        .is_ok());
        for database in [
            "sqlite://local",
            "https://db.example/game",
            "postgres:",
            "postgresql://",
        ] {
            assert!(
                validate(
                    Some("production"),
                    Some(database),
                    Some(&secret),
                    Some("https://game.example")
                )
                .is_err(),
                "{database}"
            );
        }
        assert!(validate(
            Some("production"),
            Some("postgres://db"),
            Some(&" ".repeat(32)),
            Some("https://game.example")
        )
        .is_err());
    }

    #[test]
    fn production_requires_a_valid_https_cors_allowlist() {
        let secret = "a".repeat(32);
        assert!(validate(Some("staging"), Some("postgres://db"), Some(&secret), None).is_err());
        assert!(validate(
            Some("production"),
            Some("postgres://db"),
            Some(&secret),
            Some("*")
        )
        .is_err());
        assert!(validate(
            Some("production"),
            Some("postgres://db"),
            Some(&secret),
            Some("http://game.example")
        )
        .is_err());
        assert!(validate(
            Some("production"),
            Some("postgres://db"),
            Some(&secret),
            Some("https://user:password@game.example")
        )
        .is_err());
        assert!(validate(
            Some("production"),
            Some("postgres://db"),
            Some(&secret),
            Some("https://game.example/admin")
        )
        .is_err());
        assert!(validate(
            Some("production"),
            Some("postgres://db"),
            Some(&secret),
            Some("https://game.example, https://admin.example")
        )
        .is_ok());
    }

    #[test]
    fn unknown_environment_is_rejected() {
        let secret = "a".repeat(32);
        assert!(validate(
            Some("prod"),
            Some("postgres://db"),
            Some(&secret),
            Some("https://game.example")
        )
        .is_err());
    }
}
