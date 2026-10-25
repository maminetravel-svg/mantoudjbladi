//! Chat completion providers, swappable with `AI_PROVIDER`.

mod claude;
mod gemini;
mod openai_compat;
mod sse;

use std::sync::{Arc, Mutex};

use async_trait::async_trait;
use futures::stream::{self, BoxStream, StreamExt};

pub use claude::ClaudeProvider;
pub use gemini::GeminiProvider;
pub use openai_compat::OpenAiCompatProvider;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Role {
    User,
    Assistant,
}

#[derive(Debug, Clone)]
pub struct Image {
    pub mime: &'static str,
    pub bytes: bytes::Bytes,
}

#[derive(Debug, Clone)]
pub struct AiMessage {
    pub role: Role,
    pub text: String,
    /// Only on user messages.
    pub image: Option<Image>,
}

#[derive(Debug, Clone)]
pub struct AiRequest {
    pub system: String,
    /// Alternating, starting and ending with `User`.
    pub messages: Vec<AiMessage>,
    pub max_tokens: u32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AiEvent {
    Text(String),
    /// Totals for the request; providers send it once, near the end.
    Usage {
        input: u32,
        output: u32,
    },
    /// The provider's safety filter declined to answer.
    Refused,
}

#[derive(Debug, thiserror::Error)]
pub enum AiError {
    #[error("ai provider unreachable: {0}")]
    Transport(#[from] reqwest::Error),
    #[error("ai provider returned HTTP {status}: {body}")]
    Status { status: u16, body: String },
    #[error("ai provider sent an unexpected response: {0}")]
    Protocol(String),
}

pub type AiStream = BoxStream<'static, Result<AiEvent, AiError>>;

#[async_trait]
pub trait AiProvider: Send + Sync {
    /// Short name stored with usage records, e.g. `claude`.
    fn name(&self) -> &'static str;
    async fn stream(&self, req: AiRequest) -> Result<AiStream, AiError>;
}

pub(crate) async fn check_status(res: reqwest::Response) -> Result<reqwest::Response, AiError> {
    if res.status().is_success() {
        return Ok(res);
    }
    let status = res.status().as_u16();
    let body = res
        .text()
        .await
        .unwrap_or_default()
        .chars()
        .take(500)
        .collect();
    Err(AiError::Status { status, body })
}

pub(crate) fn http_client() -> reqwest::Client {
    reqwest::Client::builder()
        .connect_timeout(std::time::Duration::from_secs(10))
        .timeout(std::time::Duration::from_secs(90))
        .build()
        .expect("http client")
}

/// Tests: replies `echo: <last user text>` in two chunks and records requests.
#[derive(Default, Clone)]
pub struct FakeAi {
    pub requests: Arc<Mutex<Vec<AiRequest>>>,
}

#[async_trait]
impl AiProvider for FakeAi {
    fn name(&self) -> &'static str {
        "fake"
    }

    async fn stream(&self, req: AiRequest) -> Result<AiStream, AiError> {
        let last = req
            .messages
            .last()
            .map(|m| m.text.clone())
            .unwrap_or_default();
        self.requests.lock().unwrap().push(req);
        let events = vec![
            Ok(AiEvent::Text("echo: ".into())),
            Ok(AiEvent::Text(last)),
            Ok(AiEvent::Usage {
                input: 10,
                output: 5,
            }),
        ];
        Ok(stream::iter(events).boxed())
    }
}
