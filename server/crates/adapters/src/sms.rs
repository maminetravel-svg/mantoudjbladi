//! SMS sending. Pick the provider with `SMS_PROVIDER`.

use std::sync::{Arc, Mutex};

use async_trait::async_trait;

#[derive(Debug, thiserror::Error)]
pub enum SmsError {
    #[error("sms provider rejected the message: {0}")]
    Rejected(String),
    #[error("sms provider unreachable: {0}")]
    Transport(#[from] reqwest::Error),
}

#[async_trait]
pub trait SmsSender: Send + Sync {
    async fn send(&self, to_e164: &str, text: &str) -> Result<(), SmsError>;
}

/// Dev only: logs the message instead of sending it.
pub struct ConsoleSms;

#[async_trait]
impl SmsSender for ConsoleSms {
    async fn send(&self, to: &str, text: &str) -> Result<(), SmsError> {
        tracing::warn!(to, text, "ConsoleSms: SMS not sent (dev provider)");
        Ok(())
    }
}

/// Tests: records every message.
#[derive(Default, Clone)]
pub struct FakeSms {
    pub sent: Arc<Mutex<Vec<(String, String)>>>,
}

impl FakeSms {
    pub fn last_to(&self, to: &str) -> Option<String> {
        let sent = self.sent.lock().unwrap();
        sent.iter()
            .rev()
            .find(|(t, _)| t == to)
            .map(|(_, m)| m.clone())
    }
}

#[async_trait]
impl SmsSender for FakeSms {
    async fn send(&self, to: &str, text: &str) -> Result<(), SmsError> {
        self.sent
            .lock()
            .unwrap()
            .push((to.to_owned(), text.to_owned()));
        Ok(())
    }
}

/// A self-hosted or local HTTP gateway (e.g. an Android phone running an SMS
/// gateway app). Sends `POST {url}` with JSON `{"to": "+213…", "message": "…"}`
/// and `Authorization: Bearer {token}`.
pub struct HttpGatewaySms {
    client: reqwest::Client,
    url: String,
    token: String,
}

impl HttpGatewaySms {
    pub fn new(url: String, token: String) -> Self {
        let client = reqwest::Client::builder()
            .timeout(std::time::Duration::from_secs(10))
            .build()
            .expect("http client");
        Self { client, url, token }
    }
}

#[async_trait]
impl SmsSender for HttpGatewaySms {
    async fn send(&self, to: &str, text: &str) -> Result<(), SmsError> {
        let res = self
            .client
            .post(&self.url)
            .bearer_auth(&self.token)
            .json(&serde_json::json!({ "to": to, "message": text }))
            .send()
            .await?;
        if res.status().is_success() {
            Ok(())
        } else {
            Err(SmsError::Rejected(format!("HTTP {}", res.status())))
        }
    }
}

/// Tries `primary`, then `secondary` if it fails.
pub struct FallbackSms<A, B>(pub A, pub B);

#[async_trait]
impl<A: SmsSender, B: SmsSender> SmsSender for FallbackSms<A, B> {
    async fn send(&self, to: &str, text: &str) -> Result<(), SmsError> {
        match self.0.send(to, text).await {
            Ok(()) => Ok(()),
            Err(e) => {
                tracing::warn!(error = %e, "primary SMS provider failed, using fallback");
                self.1.send(to, text).await
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Failing;
    #[async_trait]
    impl SmsSender for Failing {
        async fn send(&self, _: &str, _: &str) -> Result<(), SmsError> {
            Err(SmsError::Rejected("down".into()))
        }
    }

    #[tokio::test]
    async fn fallback_uses_secondary_when_primary_fails() {
        let fake = FakeSms::default();
        FallbackSms(Failing, fake.clone())
            .send("+213550000000", "hi")
            .await
            .unwrap();
        assert_eq!(fake.last_to("+213550000000").as_deref(), Some("hi"));
    }
}
