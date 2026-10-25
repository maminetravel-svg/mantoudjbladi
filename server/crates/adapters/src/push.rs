//! Push notifications. FCM HTTP v1 for Android (and later iOS through FCM).

use std::{
    sync::{Arc, Mutex},
    time::{Duration, SystemTime, UNIX_EPOCH},
};

use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use serde_json::json;
use tokio::sync::Mutex as AsyncMutex;

#[derive(Debug, thiserror::Error)]
pub enum PushError {
    /// The token is no longer valid; delete the device.
    #[error("device token unregistered")]
    Unregistered,
    #[error("push provider rejected the message: {0}")]
    Rejected(String),
    #[error("push provider unreachable: {0}")]
    Transport(#[from] reqwest::Error),
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct PushMessage {
    pub title: String,
    pub body: String,
    /// Android notification channel: `requests`, `moderation` or `general`.
    pub channel: &'static str,
    /// Notification type, entity id and deep link for tap handling.
    pub data: Vec<(String, String)>,
}

#[async_trait]
pub trait PushSender: Send + Sync {
    async fn send(&self, token: &str, msg: &PushMessage) -> Result<(), PushError>;
}

/// Dev: logs instead of sending.
pub struct ConsolePush;

#[async_trait]
impl PushSender for ConsolePush {
    async fn send(&self, token: &str, msg: &PushMessage) -> Result<(), PushError> {
        tracing::info!(
            token,
            title = msg.title,
            body = msg.body,
            "ConsolePush: not sent"
        );
        Ok(())
    }
}

/// Tests: records every message; tokens in `unregistered` fail like stale FCM tokens.
#[derive(Default, Clone)]
pub struct FakePush {
    pub sent: Arc<Mutex<Vec<(String, PushMessage)>>>,
    pub unregistered: Arc<Mutex<Vec<String>>>,
}

#[async_trait]
impl PushSender for FakePush {
    async fn send(&self, token: &str, msg: &PushMessage) -> Result<(), PushError> {
        if self.unregistered.lock().unwrap().iter().any(|t| t == token) {
            return Err(PushError::Unregistered);
        }
        self.sent
            .lock()
            .unwrap()
            .push((token.to_owned(), msg.clone()));
        Ok(())
    }
}

/// The fields of a Google service account JSON key that FCM needs.
#[derive(Debug, Clone, Deserialize)]
pub struct ServiceAccount {
    pub project_id: String,
    pub client_email: String,
    pub private_key: String,
    #[serde(default = "default_token_uri")]
    pub token_uri: String,
}

fn default_token_uri() -> String {
    "https://oauth2.googleapis.com/token".into()
}

pub struct FcmPush {
    client: reqwest::Client,
    account: ServiceAccount,
    key: jsonwebtoken::EncodingKey,
    /// Cached OAuth access token and its expiry (unix seconds).
    token: AsyncMutex<Option<(String, u64)>>,
}

impl FcmPush {
    pub fn new(account: ServiceAccount) -> Result<Self, jsonwebtoken::errors::Error> {
        let key = jsonwebtoken::EncodingKey::from_rsa_pem(account.private_key.as_bytes())?;
        let client = reqwest::Client::builder()
            .timeout(Duration::from_secs(10))
            .build()
            .expect("http client");
        Ok(Self {
            client,
            account,
            key,
            token: AsyncMutex::new(None),
        })
    }

    async fn access_token(&self) -> Result<String, PushError> {
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs();
        let mut cached = self.token.lock().await;
        if let Some((t, exp)) = cached.as_ref()
            && *exp > now + 60
        {
            return Ok(t.clone());
        }
        let claims = json!({
            "iss": self.account.client_email,
            "scope": "https://www.googleapis.com/auth/firebase.messaging",
            "aud": self.account.token_uri,
            "iat": now,
            "exp": now + 3600,
        });
        let assertion = jsonwebtoken::encode(
            &jsonwebtoken::Header::new(jsonwebtoken::Algorithm::RS256),
            &claims,
            &self.key,
        )
        .map_err(|e| PushError::Rejected(e.to_string()))?;
        #[derive(Deserialize)]
        struct TokenRes {
            access_token: String,
            expires_in: u64,
        }
        let res = self
            .client
            .post(&self.account.token_uri)
            .form(&[
                ("grant_type", "urn:ietf:params:oauth:grant-type:jwt-bearer"),
                ("assertion", assertion.as_str()),
            ])
            .send()
            .await?;
        if !res.status().is_success() {
            return Err(PushError::Rejected(format!("oauth {}", res.status())));
        }
        let t: TokenRes = res.json().await?;
        *cached = Some((t.access_token.clone(), now + t.expires_in));
        Ok(t.access_token)
    }
}

#[async_trait]
impl PushSender for FcmPush {
    async fn send(&self, token: &str, msg: &PushMessage) -> Result<(), PushError> {
        let access = self.access_token().await?;
        let data: serde_json::Map<String, serde_json::Value> = msg
            .data
            .iter()
            .map(|(k, v)| (k.clone(), json!(v)))
            .collect();
        let body = json!({ "message": {
            "token": token,
            "notification": { "title": msg.title, "body": msg.body },
            "data": data,
            "android": {
                "priority": if msg.channel == "requests" { "high" } else { "normal" },
                "notification": { "channel_id": msg.channel },
            },
        }});
        let url = format!(
            "https://fcm.googleapis.com/v1/projects/{}/messages:send",
            self.account.project_id
        );
        let res = self
            .client
            .post(url)
            .bearer_auth(access)
            .json(&body)
            .send()
            .await?;
        let status = res.status();
        if status.is_success() {
            return Ok(());
        }
        let text = res.text().await.unwrap_or_default();
        if status == reqwest::StatusCode::NOT_FOUND || text.contains("UNREGISTERED") {
            return Err(PushError::Unregistered);
        }
        Err(PushError::Rejected(format!("{status}: {text}")))
    }
}
