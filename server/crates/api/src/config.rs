use anyhow::{Context, Result, bail};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AppEnv {
    Dev,
    Test,
    Staging,
    Prod,
}

#[derive(Clone, Debug)]
pub struct Config {
    pub env: AppEnv,
    pub bind_addr: String,
    pub database_url: String,
    pub cors_origins: Vec<String>,
}

/// Origins the Tauri webview uses on each platform.
const TAURI_ORIGINS: [&str; 3] = [
    "tauri://localhost",
    "http://tauri.localhost",
    "https://tauri.localhost",
];

impl Config {
    /// Reads configuration from environment variables; fails fast on missing values.
    pub fn from_env() -> Result<Self> {
        let env = match std::env::var("APP_ENV").as_deref().unwrap_or("dev") {
            "dev" => AppEnv::Dev,
            "test" => AppEnv::Test,
            "staging" => AppEnv::Staging,
            "prod" => AppEnv::Prod,
            other => bail!("APP_ENV must be dev|test|staging|prod, got {other:?}"),
        };
        let database_url = std::env::var("DATABASE_URL").context("DATABASE_URL is not set")?;
        let bind_addr = std::env::var("BIND_ADDR").unwrap_or_else(|_| "0.0.0.0:8080".into());

        let mut cors_origins: Vec<String> = TAURI_ORIGINS.iter().map(|s| s.to_string()).collect();
        if let Ok(extra) = std::env::var("CORS_ORIGINS") {
            cors_origins.extend(
                extra
                    .split(',')
                    .map(|s| s.trim().to_owned())
                    .filter(|s| !s.is_empty()),
            );
        }
        if env == AppEnv::Dev {
            cors_origins.push("http://localhost:5173".into());
        }

        Ok(Self {
            env,
            bind_addr,
            database_url,
            cors_origins,
        })
    }

    pub fn for_tests(database_url: String) -> Self {
        Self {
            env: AppEnv::Test,
            bind_addr: "127.0.0.1:0".into(),
            database_url,
            cors_origins: TAURI_ORIGINS.iter().map(|s| s.to_string()).collect(),
        }
    }
}
