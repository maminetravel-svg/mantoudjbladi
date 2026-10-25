use anyhow::{Context, Result, bail};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AppEnv {
    Dev,
    Test,
    Staging,
    Prod,
}

#[derive(Clone, Debug)]
pub enum SmsProvider {
    Console,
    /// HTTP gateway URL and bearer token.
    HttpGateway {
        url: String,
        token: String,
    },
}

#[derive(Clone, Debug)]
pub struct Config {
    pub env: AppEnv,
    pub bind_addr: String,
    pub database_url: String,
    pub cors_origins: Vec<String>,
    /// Signs access tokens and peppers OTP hashes. At least 32 bytes.
    pub jwt_secret: Vec<u8>,
    pub sms: SmsProvider,
    /// OAuth client IDs accepted as `aud` on Google ID tokens.
    pub google_client_ids: Vec<String>,
}

/// Origins the Tauri webview uses on each platform.
const TAURI_ORIGINS: [&str; 3] = [
    "tauri://localhost",
    "http://tauri.localhost",
    "https://tauri.localhost",
];

fn list(var: &str) -> Vec<String> {
    std::env::var(var)
        .unwrap_or_default()
        .split(',')
        .map(|s| s.trim().to_owned())
        .filter(|s| !s.is_empty())
        .collect()
}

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
        cors_origins.extend(list("CORS_ORIGINS"));
        if env == AppEnv::Dev {
            cors_origins.push("http://localhost:5173".into());
        }

        let jwt_secret = std::env::var("JWT_SECRET")
            .context("JWT_SECRET is not set")?
            .into_bytes();
        if jwt_secret.len() < 32 {
            bail!("JWT_SECRET must be at least 32 bytes");
        }

        let sms = match std::env::var("SMS_PROVIDER")
            .as_deref()
            .unwrap_or("console")
        {
            "console" if matches!(env, AppEnv::Staging | AppEnv::Prod) => {
                bail!("SMS_PROVIDER=console is not allowed in {env:?}")
            }
            "console" => SmsProvider::Console,
            "http_gateway" => SmsProvider::HttpGateway {
                url: std::env::var("SMS_GATEWAY_URL").context("SMS_GATEWAY_URL is not set")?,
                token: std::env::var("SMS_GATEWAY_TOKEN")
                    .context("SMS_GATEWAY_TOKEN is not set")?,
            },
            other => bail!("unknown SMS_PROVIDER {other:?}"),
        };

        Ok(Self {
            env,
            bind_addr,
            database_url,
            cors_origins,
            jwt_secret,
            sms,
            google_client_ids: list("GOOGLE_CLIENT_IDS"),
        })
    }

    pub fn for_tests(database_url: String) -> Self {
        Self {
            env: AppEnv::Test,
            bind_addr: "127.0.0.1:0".into(),
            database_url,
            cors_origins: TAURI_ORIGINS.iter().map(|s| s.to_string()).collect(),
            jwt_secret: b"test-secret-test-secret-test-secret!".to_vec(),
            sms: SmsProvider::Console,
            google_client_ids: vec![],
        }
    }
}
