//! Verifies Google ID tokens from Android Credential Manager sign-in.

use std::time::{Duration, Instant};

use async_trait::async_trait;
use jsonwebtoken::{Algorithm, DecodingKey, Validation, decode, decode_header, jwk::JwkSet};
use serde::Deserialize;
use tokio::sync::RwLock;

const JWKS_URL: &str = "https://www.googleapis.com/oauth2/v3/certs";
const ISSUERS: [&str; 2] = ["https://accounts.google.com", "accounts.google.com"];
const JWKS_TTL: Duration = Duration::from_secs(3600);

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GoogleIdentity {
    pub sub: String,
    pub email: Option<String>,
    pub name: Option<String>,
}

#[derive(Debug, thiserror::Error)]
pub enum GoogleError {
    #[error("invalid google token: {0}")]
    Invalid(String),
    #[error("could not fetch google keys: {0}")]
    Keys(#[from] reqwest::Error),
}

#[async_trait]
pub trait GoogleVerifier: Send + Sync {
    async fn verify(&self, id_token: &str) -> Result<GoogleIdentity, GoogleError>;
}

#[derive(Deserialize)]
struct Claims {
    sub: String,
    email: Option<String>,
    email_verified: Option<bool>,
    name: Option<String>,
}

/// Checks signature (Google JWKS, cached for an hour), `iss`, `aud`, `exp`.
pub struct GoogleJwksVerifier {
    client: reqwest::Client,
    audiences: Vec<String>,
    cache: RwLock<Option<(Instant, JwkSet)>>,
}

impl GoogleJwksVerifier {
    /// `audiences` are the OAuth client IDs the app signs in with (web client ID).
    pub fn new(audiences: Vec<String>) -> Self {
        Self {
            client: reqwest::Client::new(),
            audiences,
            cache: RwLock::new(None),
        }
    }

    async fn keys(&self, force: bool) -> Result<JwkSet, GoogleError> {
        if !force
            && let Some((at, set)) = &*self.cache.read().await
            && at.elapsed() < JWKS_TTL
        {
            return Ok(set.clone());
        }
        let set: JwkSet = self
            .client
            .get(JWKS_URL)
            .send()
            .await?
            .error_for_status()?
            .json()
            .await?;
        *self.cache.write().await = Some((Instant::now(), set.clone()));
        Ok(set)
    }
}

#[async_trait]
impl GoogleVerifier for GoogleJwksVerifier {
    async fn verify(&self, id_token: &str) -> Result<GoogleIdentity, GoogleError> {
        let header = decode_header(id_token).map_err(|e| GoogleError::Invalid(e.to_string()))?;
        let kid = header
            .kid
            .ok_or_else(|| GoogleError::Invalid("missing kid".into()))?;
        let mut jwk = self.keys(false).await?.find(&kid).cloned();
        if jwk.is_none() {
            // Google rotated keys since we cached them.
            jwk = self.keys(true).await?.find(&kid).cloned();
        }
        let jwk = jwk.ok_or_else(|| GoogleError::Invalid("unknown kid".into()))?;
        let key = DecodingKey::from_jwk(&jwk).map_err(|e| GoogleError::Invalid(e.to_string()))?;

        let mut validation = Validation::new(Algorithm::RS256);
        validation.set_audience(&self.audiences);
        validation.set_issuer(&ISSUERS);
        let claims = decode::<Claims>(id_token, &key, &validation)
            .map_err(|e| GoogleError::Invalid(e.to_string()))?
            .claims;
        let email = claims.email.filter(|_| claims.email_verified == Some(true));
        Ok(GoogleIdentity {
            sub: claims.sub,
            email,
            name: claims.name,
        })
    }
}

/// Tests: accepts tokens of the form `fake:{sub}`; anything else is invalid.
pub struct FakeGoogle;

#[async_trait]
impl GoogleVerifier for FakeGoogle {
    async fn verify(&self, id_token: &str) -> Result<GoogleIdentity, GoogleError> {
        id_token
            .strip_prefix("fake:")
            .map(|sub| GoogleIdentity {
                sub: sub.to_owned(),
                email: None,
                name: Some("Test".into()),
            })
            .ok_or_else(|| GoogleError::Invalid("bad audience".into()))
    }
}
