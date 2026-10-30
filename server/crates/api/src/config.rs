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
pub enum PushProvider {
    /// Log instead of sending (dev).
    Console,
    /// FCM HTTP v1 with the service account JSON at this path.
    Fcm { service_account_file: String },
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
    pub media: MediaConfig,
    /// Official channel whose latest videos the app lists.
    pub youtube_channel_id: Option<String>,
    pub ai: AiConfig,
    pub push: PushProvider,
    /// Bearer token CI uses to publish APK releases (`POST /admin/releases`).
    pub release_token: Option<String>,
}

#[derive(Clone, Debug)]
pub enum AiProviderConfig {
    /// Assistant switched off (503 `ai_disabled`).
    None,
    Claude {
        api_key: String,
        model: Option<String>,
        effort: Option<String>,
    },
    Gemini {
        api_key: String,
        model: String,
    },
    OpenAiCompat {
        base_url: String,
        api_key: String,
        model: String,
    },
}

#[derive(Clone, Debug)]
pub struct AiConfig {
    pub provider: AiProviderConfig,
    /// Messages per user per day (UTC).
    pub daily_quota: i64,
}

#[derive(Clone, Debug)]
pub struct MediaConfig {
    /// Directory holding image variants (local store).
    pub root: std::path::PathBuf,
    /// Public URL prefix the variants are served from. Keep it the same when
    /// moving to R2 (point the hostname at the bucket) so stored URLs stay valid.
    pub base_url: String,
    /// `MEDIA_STORE=s3`: endpoint, bucket, key id, secret.
    pub s3: Option<S3Config>,
}

#[derive(Clone, Debug)]
pub struct S3Config {
    pub endpoint: String,
    pub bucket: String,
    pub key_id: String,
    pub secret: String,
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
        let media_base_url = std::env::var("PUBLIC_MEDIA_BASE_URL").unwrap_or_else(|_| {
            format!("http://{}/media", bind_addr.replace("0.0.0.0", "localhost"))
        });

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
            media: MediaConfig {
                root: std::env::var("MEDIA_ROOT")
                    .unwrap_or_else(|_| "./var/media".into())
                    .into(),
                base_url: media_base_url,
                s3: match std::env::var("MEDIA_STORE").as_deref().unwrap_or("local") {
                    "local" => None,
                    "s3" => Some(S3Config {
                        endpoint: std::env::var("S3_ENDPOINT").context("S3_ENDPOINT is not set")?,
                        bucket: std::env::var("S3_BUCKET").context("S3_BUCKET is not set")?,
                        key_id: std::env::var("S3_ACCESS_KEY_ID")
                            .context("S3_ACCESS_KEY_ID is not set")?,
                        secret: std::env::var("S3_SECRET_ACCESS_KEY")
                            .context("S3_SECRET_ACCESS_KEY is not set")?,
                    }),
                    other => bail!("MEDIA_STORE must be local|s3, got {other:?}"),
                },
            },
            youtube_channel_id: std::env::var("YOUTUBE_CHANNEL_ID")
                .ok()
                .filter(|s| !s.is_empty()),
            ai: ai_from_env()?,
            push: match std::env::var("PUSH_PROVIDER")
                .as_deref()
                .unwrap_or("console")
            {
                "console" => PushProvider::Console,
                "fcm" => PushProvider::Fcm {
                    service_account_file: std::env::var("FCM_SERVICE_ACCOUNT_FILE")
                        .context("FCM_SERVICE_ACCOUNT_FILE is not set")?,
                },
                other => bail!("PUSH_PROVIDER must be console|fcm, got {other:?}"),
            },
            release_token: std::env::var("RELEASE_UPLOAD_TOKEN")
                .ok()
                .filter(|t| t.len() >= 32),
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
            media: MediaConfig {
                root: std::env::temp_dir().join("mfb-test-media"),
                base_url: "https://media.test".into(),
                s3: None,
            },
            youtube_channel_id: None,
            ai: AiConfig {
                provider: AiProviderConfig::None,
                daily_quota: 30,
            },
            push: PushProvider::Console,
            release_token: Some("test-release-token-test-release-token".into()),
        }
    }
}

fn ai_from_env() -> Result<AiConfig> {
    let var = |k: &str| std::env::var(k).ok().filter(|v| !v.is_empty());
    let need = |k: &str| var(k).with_context(|| format!("{k} is not set"));
    let provider = match var("AI_PROVIDER").as_deref().unwrap_or("none") {
        "none" => AiProviderConfig::None,
        "claude" => AiProviderConfig::Claude {
            api_key: need("AI_API_KEY")?,
            model: var("AI_MODEL"),
            effort: var("AI_EFFORT"),
        },
        "gemini" => AiProviderConfig::Gemini {
            api_key: need("AI_API_KEY")?,
            model: need("AI_MODEL")?,
        },
        "openai_compat" => AiProviderConfig::OpenAiCompat {
            base_url: need("AI_BASE_URL")?,
            api_key: need("AI_API_KEY")?,
            model: need("AI_MODEL")?,
        },
        other => bail!("AI_PROVIDER must be none|claude|gemini|openai_compat, got {other:?}"),
    };
    let daily_quota = var("AI_DAILY_QUOTA")
        .map(|q| q.parse())
        .transpose()
        .context("AI_DAILY_QUOTA")?
        .unwrap_or(30);
    Ok(AiConfig {
        provider,
        daily_quota,
    })
}
