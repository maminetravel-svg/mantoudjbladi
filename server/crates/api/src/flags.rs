//! Runtime kill switches from the `app_config` table (plan 15.6), cached for a minute.

use std::{
    collections::HashMap,
    sync::Mutex,
    time::{Duration, Instant},
};

use sqlx::PgPool;

pub const AI_ENABLED: &str = "ai_enabled";
pub const REGISTRATIONS_ENABLED: &str = "registrations_enabled";

const TTL: Duration = Duration::from_secs(60);

#[derive(Default)]
pub struct Flags {
    cache: Mutex<Option<(Instant, HashMap<String, serde_json::Value>)>>,
}

impl Flags {
    /// Whether `key` is on. Missing rows, non-booleans and DB errors count as on,
    /// so a broken config table never takes features down.
    pub async fn enabled(&self, db: &PgPool, key: &str) -> bool {
        if let Some((at, map)) = self.cache.lock().unwrap().as_ref()
            && at.elapsed() < TTL
        {
            return map.get(key).and_then(|v| v.as_bool()).unwrap_or(true);
        }
        let rows: Vec<(String, serde_json::Value)> =
            sqlx::query_as("SELECT key, value FROM app_config")
                .fetch_all(db)
                .await
                .unwrap_or_default();
        let map: HashMap<_, _> = rows.into_iter().collect();
        let on = map.get(key).and_then(|v| v.as_bool()).unwrap_or(true);
        *self.cache.lock().unwrap() = Some((Instant::now(), map));
        on
    }

    /// Drops the cache (tests).
    pub fn reset(&self) {
        *self.cache.lock().unwrap() = None;
    }
}
