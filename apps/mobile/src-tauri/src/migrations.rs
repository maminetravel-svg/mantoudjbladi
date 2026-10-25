//! Local SQLite schema: offline outbox, local photos, persisted query cache (plan 12.1).

use tauri_plugin_sql::{Migration, MigrationKind};

pub fn all() -> Vec<Migration> {
    vec![Migration {
        version: 1,
        description: "offline outbox, local media, query cache",
        sql: "
            CREATE TABLE outbox (
                id          TEXT PRIMARY KEY,           -- client_ref (uuid)
                op          TEXT NOT NULL,              -- create_listing | update_listing | create_farmer | upload_image
                payload     TEXT NOT NULL,              -- JSON
                depends_on  TEXT,                       -- outbox id that must finish first
                status      TEXT NOT NULL DEFAULT 'queued', -- queued | sending | failed | done
                attempts    INTEGER NOT NULL DEFAULT 0,
                next_at     INTEGER NOT NULL DEFAULT 0, -- unix ms of the next try
                last_error  TEXT,
                created_at  INTEGER NOT NULL
            );
            CREATE INDEX outbox_status_idx ON outbox (status, created_at);
            CREATE TABLE id_map (
                local_id  TEXT PRIMARY KEY,
                server_id TEXT NOT NULL
            );
            CREATE TABLE local_media (
                id              TEXT PRIMARY KEY,
                data_url        TEXT NOT NULL,          -- compressed JPEG as a data URL
                status          TEXT NOT NULL DEFAULT 'queued',
                server_media_id TEXT
            );
            CREATE TABLE query_cache (
                key        TEXT PRIMARY KEY,
                data       TEXT NOT NULL,
                bytes      INTEGER NOT NULL,
                updated_at INTEGER NOT NULL
            );
        ",
        kind: MigrationKind::Up,
    }]
}
