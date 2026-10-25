//! Anthropic Messages API over raw HTTP (no official Rust SDK), streaming.

use async_trait::async_trait;
use base64::Engine;
use futures::{Stream, StreamExt};
use serde_json::{Value, json};

use super::{
    AiError, AiEvent, AiProvider, AiRequest, AiStream, Role, check_status, http_client, sse,
};

const URL: &str = "https://api.anthropic.com/v1/messages";
const API_VERSION: &str = "2026-10-21";
/// Re-runs a request a safety classifier declines on a fallback model.
const FALLBACK_BETA: &str = "server-side-fallback-2026-07-01";
pub const DEFAULT_MODEL: &str = "claude-opus-5-5";

pub struct ClaudeProvider {
    client: reqwest::Client,
    api_key: String,
    model: String,
    /// `low` suits short chat answers; raise it for harder questions.
    effort: String,
}

impl ClaudeProvider {
    pub fn new(api_key: String, model: Option<String>, effort: Option<String>) -> Self {
        Self {
            client: http_client(),
            api_key,
            model: model.unwrap_or_else(|| DEFAULT_MODEL.into()),
            effort: effort.unwrap_or_else(|| "low".into()),
        }
    }

    fn body(&self, req: &AiRequest) -> Value {
        let messages: Vec<Value> = req
            .messages
            .iter()
            .map(|m| {
                let mut content = Vec::new();
                if let Some(img) = &m.image {
                    content.push(json!({ "type": "image", "source": {
                        "type": "base64", "media_type": img.mime,
                        "data": base64::engine::general_purpose::STANDARD.encode(&img.bytes) } }));
                }
                content.push(json!({ "type": "text", "text": m.text }));
                json!({ "role": if m.role == Role::User { "user" } else { "assistant" }, "content": content })
            })
            .collect();
        json!({
            "model": self.model,
            "max_tokens": req.max_tokens,
            "stream": true,
            "system": req.system,
            "messages": messages,
            "output_config": { "effort": self.effort },
            "fallbacks": "default",
        })
    }
}

/// Maps Messages API stream events to `AiEvent`s.
fn events(data: impl Stream<Item = Result<String, AiError>> + Send + 'static) -> AiStream {
    let mut input = 0u32;
    data.filter_map(move |d| {
        let out = (|| {
            let d = d?;
            let v: Value =
                serde_json::from_str(&d).map_err(|e| AiError::Protocol(e.to_string()))?;
            Ok(match v["type"].as_str() {
                Some("message_start") => {
                    input = v["message"]["usage"]["input_tokens"].as_u64().unwrap_or(0) as u32;
                    None
                }
                Some("content_block_delta") if v["delta"]["type"] == "text_delta" => {
                    v["delta"]["text"]
                        .as_str()
                        .map(|t| AiEvent::Text(t.to_owned()))
                }
                Some("message_delta") if v["delta"]["stop_reason"] == "refusal" => {
                    Some(AiEvent::Refused)
                }
                Some("message_delta") => Some(AiEvent::Usage {
                    input,
                    output: v["usage"]["output_tokens"].as_u64().unwrap_or(0) as u32,
                }),
                Some("error") => {
                    return Err(AiError::Protocol(
                        v["error"]["message"]
                            .as_str()
                            .unwrap_or("stream error")
                            .to_owned(),
                    ));
                }
                _ => None,
            })
        })();
        std::future::ready(out.transpose())
    })
    .boxed()
}

#[async_trait]
impl AiProvider for ClaudeProvider {
    fn name(&self) -> &'static str {
        "claude"
    }

    async fn stream(&self, req: AiRequest) -> Result<AiStream, AiError> {
        let res = self
            .client
            .post(URL)
            .header("x-api-key", &self.api_key)
            .header("anthropic-version", API_VERSION)
            .header("anthropic-beta", FALLBACK_BETA)
            .json(&self.body(&req))
            .send()
            .await?;
        let res = check_status(res).await?;
        Ok(events(sse::data_events(res.bytes_stream())))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ai::{AiMessage, Image};

    #[tokio::test]
    async fn parses_stream() {
        let text = concat!(
            "event: message_start\ndata: {\"type\":\"message_start\",\"message\":{\"usage\":{\"input_tokens\":42}}}\n\n",
            "event: content_block_start\ndata: {\"type\":\"content_block_start\",\"index\":0,\"content_block\":{\"type\":\"text\",\"text\":\"\"}}\n\n",
            "event: content_block_delta\ndata: {\"type\":\"content_block_delta\",\"index\":0,\"delta\":{\"type\":\"text_delta\",\"text\":\"اسقِ \"}}\n\n",
            "event: content_block_delta\ndata: {\"type\":\"content_block_delta\",\"index\":0,\"delta\":{\"type\":\"text_delta\",\"text\":\"صباحا\"}}\n\n",
            "event: message_delta\ndata: {\"type\":\"message_delta\",\"delta\":{\"stop_reason\":\"end_turn\"},\"usage\":{\"output_tokens\":7}}\n\n",
            "event: message_stop\ndata: {\"type\":\"message_stop\"}\n\n",
        );
        let out: Vec<_> = events(sse::data_events(sse::from_text(text)))
            .map(|e| e.unwrap())
            .collect()
            .await;
        assert_eq!(
            out,
            [
                AiEvent::Text("اسقِ ".into()),
                AiEvent::Text("صباحا".into()),
                AiEvent::Usage {
                    input: 42,
                    output: 7
                }
            ]
        );
    }

    #[tokio::test]
    async fn reports_refusal_and_errors() {
        let refusal = "data: {\"type\":\"message_delta\",\"delta\":{\"stop_reason\":\"refusal\"},\"usage\":{\"output_tokens\":0}}\n\n";
        let out: Vec<_> = events(sse::data_events(sse::from_text(refusal)))
            .map(|e| e.unwrap())
            .collect()
            .await;
        assert_eq!(out, [AiEvent::Refused]);
        let err = "data: {\"type\":\"error\",\"error\":{\"type\":\"overloaded_error\",\"message\":\"Overloaded\"}}\n\n";
        let out: Vec<_> = events(sse::data_events(sse::from_text(err)))
            .collect()
            .await;
        assert!(matches!(&out[0], Err(AiError::Protocol(m)) if m == "Overloaded"));
    }

    #[test]
    fn request_body_shape() {
        let p = ClaudeProvider::new("k".into(), None, None);
        let body = p.body(&AiRequest {
            system: "sys".into(),
            messages: vec![AiMessage {
                role: Role::User,
                text: "what is this leaf disease?".into(),
                image: Some(Image {
                    mime: "image/webp",
                    bytes: bytes::Bytes::from_static(b"img"),
                }),
            }],
            max_tokens: 2000,
        });
        assert_eq!(body["model"], "claude-opus-5-5");
        assert_eq!(body["output_config"]["effort"], "low");
        assert_eq!(body["fallbacks"], "default");
        assert_eq!(
            body["messages"][0]["content"][0]["source"]["media_type"],
            "image/webp"
        );
        assert_eq!(body["messages"][0]["content"][0]["source"]["data"], "aW1n");
        assert_eq!(
            body["messages"][0]["content"][1]["text"],
            "what is this leaf disease?"
        );
        assert!(body.get("temperature").is_none() && body.get("thinking").is_none());
    }
}
