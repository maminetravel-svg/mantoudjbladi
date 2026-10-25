//! Google Gemini `streamGenerateContent` (SSE).

use async_trait::async_trait;
use base64::Engine;
use futures::{Stream, StreamExt};
use serde_json::{Value, json};

use super::{
    AiError, AiEvent, AiProvider, AiRequest, AiStream, Role, check_status, http_client, sse,
};

pub struct GeminiProvider {
    client: reqwest::Client,
    api_key: String,
    model: String,
}

impl GeminiProvider {
    pub fn new(api_key: String, model: String) -> Self {
        Self {
            client: http_client(),
            api_key,
            model,
        }
    }

    fn body(req: &AiRequest) -> Value {
        let contents: Vec<Value> = req
            .messages
            .iter()
            .map(|m| {
                let mut parts = Vec::new();
                if let Some(img) = &m.image {
                    parts.push(json!({ "inline_data": { "mime_type": img.mime,
                        "data": base64::engine::general_purpose::STANDARD.encode(&img.bytes) } }));
                }
                parts.push(json!({ "text": m.text }));
                json!({ "role": if m.role == Role::User { "user" } else { "model" }, "parts": parts })
            })
            .collect();
        json!({
            "systemInstruction": { "parts": [{ "text": req.system }] },
            "contents": contents,
            "generationConfig": { "maxOutputTokens": req.max_tokens },
        })
    }
}

fn events(data: impl Stream<Item = Result<String, AiError>> + Send + 'static) -> AiStream {
    data.flat_map(|d| {
        let out: Vec<Result<AiEvent, AiError>> = match d.and_then(|d| {
            serde_json::from_str::<Value>(&d).map_err(|e| AiError::Protocol(e.to_string()))
        }) {
            Err(e) => vec![Err(e)],
            Ok(v) => {
                let mut out = Vec::new();
                let cand = &v["candidates"][0];
                if let Some(parts) = cand["content"]["parts"].as_array() {
                    out.extend(
                        parts
                            .iter()
                            .filter_map(|p| p["text"].as_str())
                            .map(|t| Ok(AiEvent::Text(t.to_owned()))),
                    );
                }
                if matches!(
                    cand["finishReason"].as_str(),
                    Some("SAFETY" | "PROHIBITED_CONTENT" | "BLOCKLIST")
                ) || v["promptFeedback"]["blockReason"].is_string()
                {
                    out.push(Ok(AiEvent::Refused));
                }
                // Gemini repeats running totals; the last one wins downstream.
                if let Some(u) = v.get("usageMetadata")
                    && cand["finishReason"].is_string()
                {
                    out.push(Ok(AiEvent::Usage {
                        input: u["promptTokenCount"].as_u64().unwrap_or(0) as u32,
                        output: u["candidatesTokenCount"].as_u64().unwrap_or(0) as u32,
                    }));
                }
                out
            }
        };
        futures::stream::iter(out)
    })
    .boxed()
}

#[async_trait]
impl AiProvider for GeminiProvider {
    fn name(&self) -> &'static str {
        "gemini"
    }

    async fn stream(&self, req: AiRequest) -> Result<AiStream, AiError> {
        let url = format!(
            "https://generativelanguage.googleapis.com/v1beta/models/{}:streamGenerateContent?alt=sse",
            self.model
        );
        let res = self
            .client
            .post(url)
            .header("x-goog-api-key", &self.api_key)
            .json(&Self::body(&req))
            .send()
            .await?;
        let res = check_status(res).await?;
        Ok(events(sse::data_events(res.bytes_stream())))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn parses_stream() {
        let text = concat!(
            "data: {\"candidates\":[{\"content\":{\"parts\":[{\"text\":\"Arrosez \"}],\"role\":\"model\"}}],\"usageMetadata\":{\"promptTokenCount\":30}}\n\n",
            "data: {\"candidates\":[{\"content\":{\"parts\":[{\"text\":\"le matin.\"}],\"role\":\"model\"},\"finishReason\":\"STOP\"}],\"usageMetadata\":{\"promptTokenCount\":30,\"candidatesTokenCount\":6}}\n\n",
        );
        let out: Vec<_> = events(sse::data_events(sse::from_text(text)))
            .map(|e| e.unwrap())
            .collect()
            .await;
        assert_eq!(
            out,
            [
                AiEvent::Text("Arrosez ".into()),
                AiEvent::Text("le matin.".into()),
                AiEvent::Usage {
                    input: 30,
                    output: 6
                }
            ]
        );
    }

    #[tokio::test]
    async fn safety_block_is_a_refusal() {
        let text = "data: {\"candidates\":[{\"finishReason\":\"SAFETY\"}]}\n\n";
        let out: Vec<_> = events(sse::data_events(sse::from_text(text)))
            .map(|e| e.unwrap())
            .collect()
            .await;
        assert_eq!(out, [AiEvent::Refused]);
    }
}
