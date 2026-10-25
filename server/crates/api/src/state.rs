use std::sync::Arc;

use adapters::{
    google::{GoogleJwksVerifier, GoogleVerifier},
    sms::{ConsoleSms, HttpGatewaySms, SmsSender},
};
use media::{LocalDiskStore, MediaStore};
use sqlx::PgPool;
use tokio::sync::Semaphore;

use crate::{Config, auth::Tokens, config::SmsProvider};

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
        Ok(Self {
            db,
            tokens: Tokens::new(&config.jwt_secret),
            config: Arc::new(config),
            sms,
            google,
            media,
            image_slots: Arc::new(Semaphore::new(cpu_slots())),
            videos: Default::default(),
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
