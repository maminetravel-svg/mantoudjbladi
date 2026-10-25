//! Any OpenAI-compatible `/chat/completions` endpoint (many hosts serve one).

use async_trait::async_trait;
use base64::Engine;
use futures::{Stream, StreamExt};
use serde_json::{Value, json};

use super::{
    AiError, AiEvent, AiProvider, AiRequest, AiStream, Role, check_status, http_client, sse,
};

pub struct OpenAiCompatProvider {
    client: reqwest::Client,
    base_url: String,
    api_key: String,
    model: String,
}

impl OpenAiCompatProvider {
    pub fn new(base_url: String, api_key: String, model: String) -> Self {
        Self {
            client: http_client(),
            base_url: base_url.trim_end_matches('/').to_owned(),
            api_key,
            model,
        }
    }

    fn body(&self, req: &AiRequest) -> Value {
        let mut messages = vec![json!({ "role": "system", "content": req.system })];
        messages.extend(req.messages.iter().map(|m| {
            let role = if m.role == Role::User { "user" } else { "assistant" };
            match &m.image {
                Some(img) => json!({ "role": role, "content": [
                    { "type": "text", "text": m.text },
                    { "type": "image_url", "image_url": { "url": format!("data:{};base64,{}", img.mime,
                        base64::engine::general_purpose::STANDARD.encode(&img.bytes)) } },
                ] }),
                None => json!({ "role": role, "content": m.text }),
            }
        }));
        json!({
            "model": self.model,
            "stream": true,
            "stream_options": { "include_usage": true },
            "max_tokens": req.max_tokens,
            "messages": messages,
        })
    }
}

fn events(data: impl Stream<Item = Result<String, AiError>> + Send + 'static) -> AiStream {
    data.filter(|d| std::future::ready(!matches!(d, Ok(s) if s.trim() == "[DONE]")))
        .flat_map(|d| {
            let out: Vec<Result<AiEvent, AiError>> = match d.and_then(|d| {
                serde_json::from_str::<Value>(&d).map_err(|e| AiError::Protocol(e.to_string()))
            }) {
                Err(e) => vec![Err(e)],
                Ok(v) => {
                    let mut out = Vec::new();
                    let choice = &v["choices"][0];
                    if let Some(t) = choice["delta"]["content"].as_str()
                        && !t.is_empty()
                    {
                        out.push(Ok(AiEvent::Text(t.to_owned())));
                    }
                    if choice["finish_reason"] == "content_filter" {
                        out.push(Ok(AiEvent::Refused));
                    }
                    if let Some(u) = v.get("usage").filter(|u| u.is_object()) {
                        out.push(Ok(AiEvent::Usage {
                            input: u["prompt_tokens"].as_u64().unwrap_or(0) as u32,
                            output: u["completion_tokens"].as_u64().unwrap_or(0) as u32,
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
impl AiProvider for OpenAiCompatProvider {
    fn name(&self) -> &'static str {
        "openai_compat"
    }

    async fn stream(&self, req: AiRequest) -> Result<AiStream, AiError> {
        let res = self
            .client
            .post(format!("{}/chat/completions", self.base_url))
            .bearer_auth(&self.api_key)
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

    #[tokio::test]
    async fn parses_stream() {
        let text = concat!(
            "data: {\"choices\":[{\"delta\":{\"role\":\"assistant\",\"content\":\"\"}}]}\n\n",
            "data: {\"choices\":[{\"delta\":{\"content\":\"Bonjour\"}}]}\n\n",
            "data: {\"choices\":[{\"delta\":{},\"finish_reason\":\"stop\"}]}\n\n",
            "data: {\"choices\":[],\"usage\":{\"prompt_tokens\":12,\"completion_tokens\":3}}\n\n",
            "data: [DONE]\n\n",
        );
        let out: Vec<_> = events(sse::data_events(sse::from_text(text)))
            .map(|e| e.unwrap())
            .collect()
            .await;
        assert_eq!(
            out,
            [
                AiEvent::Text("Bonjour".into()),
                AiEvent::Usage {
                    input: 12,
                    output: 3
                }
            ]
        );
    }
}
