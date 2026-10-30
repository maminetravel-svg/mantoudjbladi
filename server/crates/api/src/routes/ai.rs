//! Farming assistant: one streaming endpoint; the provider is configuration.

use std::{
    convert::Infallible,
    sync::{Arc, Mutex},
};

use adapters::ai::{AiEvent, AiMessage, AiRequest, Image, Role as AiRole};
use axum::{
    extract::State,
    http::StatusCode,
    response::sse::{Event, KeepAlive, Sse},
};
use futures::{Stream, StreamExt, stream};
use serde::Deserialize;
use serde_json::json;
use time::OffsetDateTime;
use utoipa::ToSchema;
use utoipa_axum::{router::OpenApiRouter, routes};
use uuid::Uuid;

use crate::{
    AppState,
    error::{ApiError, ApiResult},
    extract::{ApiJson, AuthUser},
};

const MAX_MESSAGES: usize = 20;
const MAX_MESSAGE_CHARS: usize = 2_000;
/// Roughly 4k tokens of history; older turns are dropped first.
const MAX_HISTORY_CHARS: usize = 12_000;
const MAX_REPLY_TOKENS: u32 = 1_500;

pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new().routes(routes!(chat))
}

#[derive(Debug, Clone, Copy, Deserialize, ToSchema, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum ChatRole {
    User,
    Assistant,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct ChatMessage {
    pub role: ChatRole,
    pub text: String,
}

#[derive(Debug, Default, Deserialize, ToSchema)]
pub struct ChatContext {
    /// The Listing the user is looking at ("Ask about this crop").
    pub listing_id: Option<Uuid>,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct ChatRequest {
    /// The conversation so far, oldest first, ending with the user's question.
    pub messages: Vec<ChatMessage>,
    #[serde(default)]
    pub context: ChatContext,
    /// A photo the user uploaded (e.g. a sick leaf), attached to the last question.
    pub media_id: Option<Uuid>,
    /// Reply language, `ar` or `fr`; defaults to the user's language.
    pub locale: Option<String>,
}

fn validate(messages: Vec<ChatMessage>) -> ApiResult<Vec<AiMessage>> {
    if messages.is_empty() || messages.len() > MAX_MESSAGES {
        return Err(ApiError::field("messages", "count"));
    }
    if messages.last().map(|m| m.role) != Some(ChatRole::User) {
        return Err(ApiError::field("messages", "must_end_with_user"));
    }
    let mut out: Vec<AiMessage> = Vec::with_capacity(messages.len());
    for (i, m) in messages.into_iter().enumerate() {
        let text = m.text.trim().to_owned();
        if text.is_empty() || text.chars().count() > MAX_MESSAGE_CHARS {
            return Err(ApiError::field(format!("messages[{i}].text"), "length"));
        }
        let role = if m.role == ChatRole::User {
            AiRole::User
        } else {
            AiRole::Assistant
        };
        // Merge consecutive same-role turns so providers get strict alternation.
        match out.last_mut() {
            Some(prev) if prev.role == role => {
                prev.text.push_str("\n\n");
                prev.text.push_str(&text);
            }
            _ => out.push(AiMessage {
                role,
                text,
                image: None,
            }),
        }
    }
    // Keep the newest turns within the budget, always starting on a user turn.
    let mut total = 0;
    let mut keep_from = out.len();
    for (i, m) in out.iter().enumerate().rev() {
        total += m.text.chars().count();
        if total > MAX_HISTORY_CHARS && i != out.len() - 1 {
            break;
        }
        keep_from = i;
    }
    let mut kept: Vec<AiMessage> = out.split_off(keep_from);
    while kept.first().is_some_and(|m| m.role != AiRole::User) {
        kept.remove(0);
    }
    Ok(kept)
}

/// Builds the system prompt from what the server knows about the user and
/// the question. Kept on the server so clients cannot change the rules.
async fn system_prompt(
    state: &AppState,
    user: &AuthUser,
    locale: &str,
    context: &ChatContext,
    question: &str,
) -> ApiResult<String> {
    let language = if locale == "fr" { "French" } else { "Arabic" };
    let today = OffsetDateTime::now_utc().date();
    let mut p = format!(
        "You are the farming assistant in Mantoudj Bladi, an app that connects Algerian farmers, field agents and buyers. \
         You help with practical agricultural questions: crops, irrigation, soil, pests and diseases, planting calendars, \
         harvest, storage, and selling produce in Algeria.\n\n\
         Reply in {language}. Users write in Algerian Darija, Modern Standard Arabic or French; understand all three, and answer \
         in plain {language} a farmer can act on. Keep answers short (a few sentences or a short list) unless the user asks for \
         detail. Give concrete amounts, timings and product types when you can. Before any pesticide or treatment advice, remind \
         the user to follow the label and, when unsure, to ask the local agricultural services (DSA) or an agronomist. You do not \
         have live market prices, so do not state current prices as fact.\n\n\
         If a question is not about farming or using this app, say briefly that you can only help with farming topics.\n\n\
         Today is {today}; the season matters for your advice."
    );

    #[derive(sqlx::FromRow)]
    struct Who {
        role: Option<String>,
        wilaya: Option<String>,
    }
    let who: Who = sqlx::query_as(
        "SELECT u.role::text AS role, w.name_fr AS wilaya FROM users u
         LEFT JOIN wilayas w ON w.code = u.wilaya_code WHERE u.id = $1",
    )
    .bind(user.id)
    .fetch_one(&state.db)
    .await?;
    if let Some(role) = who.role {
        p.push_str(&format!("\n\nThe user is a {role}"));
        if let Some(w) = who.wilaya {
            p.push_str(&format!(" in the wilaya of {w}"));
        }
        p.push('.');
    }

    if let Some(listing_id) = context.listing_id {
        #[derive(sqlx::FromRow)]
        struct L {
            kind: String,
            intent: String,
            title: String,
            description: String,
            wilaya: String,
            crop: Option<String>,
            stage: Option<String>,
            planting_date: Option<time::Date>,
            quantity: Option<i32>,
        }
        let l: Option<L> = sqlx::query_as(
            "SELECT l.kind::text AS kind, l.intent::text AS intent, l.title, l.description, w.name_fr AS wilaya,
                    ct.name_fr AS crop, c.stage::text AS stage, c.planting_date, c.estimated_quantity_kg AS quantity
             FROM listings l JOIN wilayas w ON w.code = l.wilaya_code
             LEFT JOIN crop_details c ON c.listing_id = l.id LEFT JOIN crop_types ct ON ct.id = c.crop_type_id
             WHERE l.id = $1 AND (l.status = 'approved' OR $2 IN (SELECT listing_managers(l.id)))",
        )
        .bind(listing_id)
        .bind(user.id)
        .fetch_optional(&state.db)
        .await?;
        let l = l.ok_or_else(|| ApiError::field("context.listing_id", "unknown"))?;
        p.push_str(&format!(
            "\n\nThe user is asking about this {} {} listing in {}: \"{}\".",
            l.kind, l.intent, l.wilaya, l.title
        ));
        if let Some(c) = l.crop {
            p.push_str(&format!(" Crop: {c}."));
        }
        if let Some(s) = l.stage {
            p.push_str(&format!(" Stage: {s}."));
        }
        if let Some(d) = l.planting_date {
            p.push_str(&format!(" Planted: {d}."));
        }
        if let Some(q) = l.quantity {
            p.push_str(&format!(" Estimated quantity: {q} kg."));
        }
        if !l.description.is_empty() {
            p.push_str(&format!(
                " Description: {}",
                l.description.chars().take(500).collect::<String>()
            ));
        }
    }

    // Cheap grounding: verified tips that share words with the question.
    let tips: Vec<(String, String)> = sqlx::query_as(
        "SELECT topic, content FROM knowledge_posts
         WHERE verified AND search @@ websearch_to_tsquery('simple', immutable_unaccent(
               array_to_string(ARRAY(SELECT w FROM regexp_split_to_table($1, '\\s+') w WHERE length(w) >= 3), ' or ')))
         ORDER BY ts_rank(search, websearch_to_tsquery('simple', immutable_unaccent(
               array_to_string(ARRAY(SELECT w FROM regexp_split_to_table($1, '\\s+') w WHERE length(w) >= 3), ' or ')))) DESC
         LIMIT 3",
    )
    .bind(question)
    .fetch_all(&state.db)
    .await?;
    if !tips.is_empty() {
        p.push_str(
            "\n\nLocal knowledge shared by users and checked by the team (use it when relevant):",
        );
        for (topic, content) in tips {
            p.push_str(&format!(
                "\n- [{topic}] {}",
                content.chars().take(800).collect::<String>()
            ));
        }
    }
    Ok(p)
}

async fn load_image(state: &AppState, user: &AuthUser, media_id: Uuid) -> ApiResult<Image> {
    let key: Option<String> =
        sqlx::query_scalar("SELECT storage_key FROM media WHERE id = $1 AND owner_user_id = $2")
            .bind(media_id)
            .bind(user.id)
            .fetch_optional(&state.db)
            .await?;
    let key = key.ok_or_else(|| ApiError::field("media_id", "unknown_media"))?;
    let bytes = state
        .media
        .get(&format!("{key}/card.webp"))
        .await
        .map_err(|e| anyhow::anyhow!(e))?;
    Ok(Image {
        mime: "image/webp",
        bytes,
    })
}

/// Ask the farming assistant. Streams Server-Sent Events:
/// `delta` `{"text": "..."}` (append to the answer), then one of
/// `done` `{"input_tokens", "output_tokens", "remaining_today"}`,
/// `refused` `{}` (the provider declined), or `error` `{"code": "ai_unavailable"}`.
#[utoipa::path(post, path = "/ai/chat", tag = "ai", security(("bearer" = [])), request_body = ChatRequest,
    responses(
        (status = 200, description = "Event stream", content_type = "text/event-stream", body = String),
        (status = 422, description = "Invalid conversation", body = crate::error::Problem),
        (status = 429, description = "`ai_quota_exceeded`", body = crate::error::Problem),
        (status = 502, description = "`ai_unavailable`", body = crate::error::Problem),
        (status = 503, description = "`ai_disabled`", body = crate::error::Problem),
    ))]
async fn chat(
    State(state): State<AppState>,
    user: AuthUser,
    ApiJson(body): ApiJson<ChatRequest>,
) -> ApiResult<Sse<impl Stream<Item = Result<Event, Infallible>>>> {
    if !state
        .flags
        .enabled(&state.db, crate::flags::AI_ENABLED)
        .await
    {
        return Err(ApiError::Status(
            StatusCode::SERVICE_UNAVAILABLE,
            "ai_disabled",
        ));
    }
    let provider = state.ai.clone().ok_or(ApiError::Status(
        StatusCode::SERVICE_UNAVAILABLE,
        "ai_disabled",
    ))?;
    if user.actor.blocked || (user.role().is_none() && !user.actor.is_admin()) {
        return Err(ApiError::Forbidden);
    }
    let mut messages = validate(body.messages)?;
    let user_locale: String = sqlx::query_scalar("SELECT locale FROM users WHERE id = $1")
        .bind(user.id)
        .fetch_one(&state.db)
        .await?;
    let locale = match body.locale.as_deref() {
        None => user_locale,
        Some(l @ ("ar" | "fr")) => l.to_owned(),
        Some(_) => return Err(ApiError::field("locale", "unsupported")),
    };
    let question = messages.last().map(|m| m.text.clone()).unwrap_or_default();
    if let Some(media_id) = body.media_id
        && let Some(last) = messages.last_mut()
    {
        last.image = Some(load_image(&state, &user, media_id).await?);
    }
    let system = system_prompt(&state, &user, &locale, &body.context, &question).await?;

    // Reserve today's slot first so parallel requests cannot exceed the quota.
    let quota = state.config.ai.daily_quota;
    let usage_id: Option<i64> = sqlx::query_scalar(
        "INSERT INTO ai_usage (user_id, provider, tokens_in, tokens_out)
         SELECT $1, $2, 0, 0
         WHERE (SELECT count(*) FROM ai_usage WHERE user_id = $1 AND at >= date_trunc('day', now() AT TIME ZONE 'UTC') AT TIME ZONE 'UTC') < $3
         RETURNING id",
    )
    .bind(user.id)
    .bind(provider.name())
    .bind(quota)
    .fetch_optional(&state.db)
    .await?;
    let usage_id = usage_id.ok_or(ApiError::Status(
        StatusCode::TOO_MANY_REQUESTS,
        "ai_quota_exceeded",
    ))?;
    let used: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM ai_usage WHERE user_id = $1 AND at >= date_trunc('day', now() AT TIME ZONE 'UTC') AT TIME ZONE 'UTC'",
    )
    .bind(user.id)
    .fetch_one(&state.db)
    .await?;

    let req = AiRequest {
        system,
        messages,
        max_tokens: MAX_REPLY_TOKENS,
    };
    let upstream = match provider.stream(req).await {
        Ok(s) => s,
        Err(e) => {
            tracing::error!(error = %e, provider = provider.name(), "ai request failed");
            // Give the slot back: the user got nothing.
            sqlx::query("DELETE FROM ai_usage WHERE id = $1")
                .bind(usage_id)
                .execute(&state.db)
                .await?;
            return Err(ApiError::Status(StatusCode::BAD_GATEWAY, "ai_unavailable"));
        }
    };

    let tokens = Arc::new(Mutex::new((0u32, 0u32)));
    let outcome = Arc::new(Mutex::new(None::<Event>));
    let (t, o) = (tokens.clone(), outcome.clone());
    let events = upstream.filter_map(move |e| {
        let ev = match e {
            Ok(AiEvent::Text(text)) => Some(
                Event::default()
                    .event("delta")
                    .json_data(json!({ "text": text }))
                    .unwrap(),
            ),
            Ok(AiEvent::Usage { input, output }) => {
                *t.lock().unwrap() = (input, output);
                None
            }
            Ok(AiEvent::Refused) => {
                *o.lock().unwrap() = Some(Event::default().event("refused").data("{}"));
                None
            }
            Err(err) => {
                tracing::error!(error = %err, "ai stream failed");
                *o.lock().unwrap() = Some(
                    Event::default()
                        .event("error")
                        .data(r#"{"code":"ai_unavailable"}"#),
                );
                None
            }
        };
        std::future::ready(ev.map(Ok))
    });
    let db = state.db.clone();
    let finish = stream::once(async move {
        let (input, output) = *tokens.lock().unwrap();
        if let Err(e) =
            sqlx::query("UPDATE ai_usage SET tokens_in = $2, tokens_out = $3 WHERE id = $1")
                .bind(usage_id)
                .bind(input as i32)
                .bind(output as i32)
                .execute(&db)
                .await
        {
            tracing::error!(error = %e, "recording ai usage failed");
        }
        let ended = outcome.lock().unwrap().take();
        Ok(ended.unwrap_or_else(|| {
            Event::default()
                .event("done")
                .json_data(json!({ "input_tokens": input, "output_tokens": output,
                                   "remaining_today": (quota - used).max(0) }))
                .unwrap()
        }))
    });
    Ok(Sse::new(events.chain(finish)).keep_alive(KeepAlive::default()))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn m(role: ChatRole, text: &str) -> ChatMessage {
        ChatMessage {
            role,
            text: text.into(),
        }
    }

    #[test]
    fn merges_same_role_turns_and_requires_final_user_turn() {
        let out = validate(vec![m(ChatRole::User, "a"), m(ChatRole::User, "b")]).unwrap();
        assert_eq!(out.len(), 1);
        assert_eq!(out[0].text, "a\n\nb");
        assert!(validate(vec![m(ChatRole::User, "a"), m(ChatRole::Assistant, "b")]).is_err());
        assert!(validate(vec![]).is_err());
    }

    #[test]
    fn drops_oldest_turns_over_budget_but_keeps_last_question() {
        let long = "x".repeat(MAX_MESSAGE_CHARS);
        let mut msgs = vec![];
        for _ in 0..9 {
            msgs.push(m(ChatRole::User, &long));
            msgs.push(m(ChatRole::Assistant, &long));
        }
        msgs.push(m(ChatRole::User, "latest?"));
        let out = validate(msgs).unwrap();
        assert_eq!(out.last().unwrap().text, "latest?");
        assert_eq!(out[0].role, AiRole::User);
        let total: usize = out.iter().map(|m| m.text.chars().count()).sum();
        assert!(total <= MAX_HISTORY_CHARS + 10, "{total}");
    }
}
