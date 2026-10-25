//! Latest videos from the official YouTube channel, via its public RSS feed
//! (no API key or quota). Cached for an hour.

use std::{
    sync::Arc,
    time::{Duration, Instant},
};

use axum::{Json, extract::State, http::header, response::IntoResponse};
use serde::{Deserialize, Serialize};
use tokio::sync::RwLock;
use utoipa::ToSchema;
use utoipa_axum::{router::OpenApiRouter, routes};

use crate::{AppState, error::ApiResult};

const TTL: Duration = Duration::from_secs(3600);

pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new().routes(routes!(list_videos))
}

#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct Video {
    pub id: String,
    pub title: String,
    /// RFC 3339.
    pub published: String,
    pub thumbnail: String,
}

/// Shared cache: (fetched at, videos).
pub type Cache = Arc<RwLock<Option<(Instant, Vec<Video>)>>>;

#[derive(Deserialize)]
struct Feed {
    #[serde(rename = "entry", default)]
    entries: Vec<Entry>,
}

#[derive(Deserialize)]
struct Entry {
    #[serde(rename = "videoId")]
    video_id: String,
    title: String,
    published: String,
}

/// Parses a channel's `feeds/videos.xml`.
pub fn parse_feed(xml: &str) -> Result<Vec<Video>, quick_xml::DeError> {
    let feed: Feed = quick_xml::de::from_str(xml)?;
    Ok(feed
        .entries
        .into_iter()
        .filter(|e| domain::youtube::video_id(&e.video_id).is_some())
        .map(|e| Video {
            thumbnail: format!("https://i.ytimg.com/vi/{}/hqdefault.jpg", e.video_id),
            id: e.video_id,
            title: e.title,
            published: e.published,
        })
        .collect())
}

async fn fetch(channel: &str) -> anyhow::Result<Vec<Video>> {
    let url = format!("https://www.youtube.com/feeds/videos.xml?channel_id={channel}");
    let xml = reqwest::Client::new()
        .get(url)
        .timeout(Duration::from_secs(10))
        .send()
        .await?
        .error_for_status()?
        .text()
        .await?;
    Ok(parse_feed(&xml)?)
}

/// The channel's latest videos, newest first. Empty if no channel is configured.
#[utoipa::path(get, path = "/videos", tag = "media", security(()),
    responses((status = 200, description = "Videos", body = Vec<Video>)))]
async fn list_videos(State(state): State<AppState>) -> ApiResult<impl IntoResponse> {
    let cache_header = [(header::CACHE_CONTROL, "public, max-age=600")];
    let Some(channel) = state.config.youtube_channel_id.clone() else {
        return Ok((cache_header, Json(Vec::new())));
    };
    if let Some((at, videos)) = &*state.videos.read().await
        && at.elapsed() < TTL
    {
        return Ok((cache_header, Json(videos.clone())));
    }
    match fetch(&channel).await {
        Ok(videos) => {
            *state.videos.write().await = Some((Instant::now(), videos.clone()));
            Ok((cache_header, Json(videos)))
        }
        Err(e) => {
            // Serve stale data rather than nothing if YouTube is unreachable.
            tracing::warn!(error = %e, "fetching YouTube feed failed");
            let stale = state
                .videos
                .read()
                .await
                .as_ref()
                .map(|(_, v)| v.clone())
                .unwrap_or_default();
            Ok((cache_header, Json(stale)))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::parse_feed;

    #[test]
    fn parses_channel_feed() {
        let xml = r#"<?xml version="1.0" encoding="UTF-8"?>
<feed xmlns:yt="http://www.youtube.com/xml/schemas/2015" xmlns:media="http://search.yahoo.com/mrss/" xmlns="http://www.w3.org/2005/Atom">
 <title>Mantoudj Bladi</title>
 <entry>
  <id>yt:video:dQw4w9WgXcQ</id>
  <yt:videoId>dQw4w9WgXcQ</yt:videoId>
  <title>زراعة الطماطم في البيوت البلاستيكية</title>
  <published>2026-10-01T10:00:00+00:00</published>
 </entry>
 <entry>
  <id>yt:video:abcdefghijk</id>
  <yt:videoId>abcdefghijk</yt:videoId>
  <title>Irrigation goutte à goutte</title>
  <published>2026-09-20T10:00:00+00:00</published>
 </entry>
</feed>"#;
        let v = parse_feed(xml).unwrap();
        assert_eq!(v.len(), 2);
        assert_eq!(v[0].id, "dQw4w9WgXcQ");
        assert_eq!(v[0].title, "زراعة الطماطم في البيوت البلاستيكية");
        assert_eq!(
            v[1].thumbnail,
            "https://i.ytimg.com/vi/abcdefghijk/hqdefault.jpg"
        );
    }
}
