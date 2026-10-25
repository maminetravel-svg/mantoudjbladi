use std::sync::Arc;

use adapters::{
    google::{GoogleJwksVerifier, GoogleVerifier},
    sms::{ConsoleSms, HttpGatewaySms, SmsSender},
};
use sqlx::PgPool;

use crate::{Config, auth::Tokens, config::SmsProvider};

#[derive(Clone)]
pub struct AppState {
    pub db: PgPool,
    pub config: Arc<Config>,
    pub tokens: Tokens,
    pub sms: Arc<dyn SmsSender>,
    pub google: Arc<dyn GoogleVerifier>,
}

impl AppState {
    /// Production wiring: adapters chosen from configuration.
    pub fn from_config(db: PgPool, config: Config) -> Self {
        let sms: Arc<dyn SmsSender> = match &config.sms {
            SmsProvider::Console => Arc::new(ConsoleSms),
            SmsProvider::HttpGateway { url, token } => {
                Arc::new(HttpGatewaySms::new(url.clone(), token.clone()))
            }
        };
        let google = Arc::new(GoogleJwksVerifier::new(config.google_client_ids.clone()));
        Self {
            db,
            tokens: Tokens::new(&config.jwt_secret),
            config: Arc::new(config),
            sms,
            google,
        }
    }
}
