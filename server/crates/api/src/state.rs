use std::sync::Arc;

use anyhow::Context;

use adapters::{
    ai::{AiProvider, ClaudeProvider, GeminiProvider, OpenAiCompatProvider},
    google::{GoogleJwksVerifier, GoogleVerifier},
    push::{ConsolePush, FcmPush, PushSender},
    sms::{ConsoleSms, HttpGatewaySms, SmsSender},
};
use media::{LocalDiskStore, MediaStore};
use sqlx::PgPool;
use tokio::sync::Semaphore;

use crate::{
    Config,
    auth::Tokens,
    config::{AiProviderConfig, PushProvider, SmsProvider},
};

#[derive(Clone)]
pub struct AppState {
    pub db: PgPool,
    pub config: Arc<Config>,
    pub tokens: Tokens,
    pub sms: Arc<dyn SmsSender>,
    pub google: Arc<dyn GoogleVerifier>,
    pub media: Arc<dyn MediaStore>,
    /// Bounds concurrent image processing to the CPU count.
    pub image_slots: Arc<Semaphore>,
    pub videos: crate::routes::videos::Cache,
    /// `None` when the assistant is switched off.
    pub ai: Option<Arc<dyn AiProvider>>,
    pub push: Arc<dyn PushSender>,
    pub flags: Arc<crate::flags::Flags>,
}

impl AppState {
    /// Production wiring: adapters chosen from configuration.
    pub fn from_config(db: PgPool, config: Config) -> anyhow::Result<Self> {
        let sms: Arc<dyn SmsSender> = match &config.sms {
            SmsProvider::Console => Arc::new(ConsoleSms),
            SmsProvider::HttpGateway { url, token } => {
                Arc::new(HttpGatewaySms::new(url.clone(), token.clone()))
            }
        };
        let google = Arc::new(GoogleJwksVerifier::new(config.google_client_ids.clone()));
        let media = media_store(&config)?;
        let config_ai = config.ai.provider.clone();
        let push: Arc<dyn PushSender> = match &config.push {
            PushProvider::Console => Arc::new(ConsolePush),
            PushProvider::Fcm {
                service_account_file,
            } => {
                let json = std::fs::read_to_string(service_account_file)
                    .with_context(|| format!("reading {service_account_file}"))?;
                Arc::new(FcmPush::new(serde_json::from_str(&json)?)?)
            }
        };
        Ok(Self {
            db,
            tokens: Tokens::new(&config.jwt_secret),
            config: Arc::new(config),
            sms,
            google,
            media,
            image_slots: Arc::new(Semaphore::new(cpu_slots())),
            videos: Default::default(),
            ai: ai_provider(&config_ai),
            push,
            flags: Default::default(),
        })
    }
}

pub fn cpu_slots() -> usize {
    std::thread::available_parallelism().map_or(2, |n| n.get())
}

fn media_store(config: &Config) -> anyhow::Result<Arc<dyn MediaStore>> {
    let m = &config.media;
    match &m.s3 {
        None => Ok(Arc::new(LocalDiskStore::new(&m.root, &m.base_url))),
        #[cfg(feature = "s3")]
        Some(s3) => Ok(Arc::new(media::store::S3Store::new(
            &s3.endpoint,
            &s3.bucket,
            &s3.key_id,
            &s3.secret,
            &m.base_url,
        )?)),
        #[cfg(not(feature = "s3"))]
        Some(_) => anyhow::bail!("MEDIA_STORE=s3 needs the api built with `--features s3`"),
    }
}

fn ai_provider(c: &AiProviderConfig) -> Option<Arc<dyn AiProvider>> {
    Some(match c.clone() {
        AiProviderConfig::None => return None,
        AiProviderConfig::Claude {
            api_key,
            model,
            effort,
        } => Arc::new(ClaudeProvider::new(api_key, model, effort)),
        AiProviderConfig::Gemini { api_key, model } => {
            Arc::new(GeminiProvider::new(api_key, model))
        }
        AiProviderConfig::OpenAiCompat {
            base_url,
            api_key,
            model,
        } => Arc::new(OpenAiCompatProvider::new(base_url, api_key, model)),
    })
}
