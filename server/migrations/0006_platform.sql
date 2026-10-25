CREATE TABLE otp_challenges (
    id          uuid PRIMARY KEY,
    phone       text NOT NULL,
    code_hash   text NOT NULL,
    attempts    smallint NOT NULL DEFAULT 0,
    expires_at  timestamptz NOT NULL,
    consumed_at timestamptz,
    ip          inet,
    created_at  timestamptz NOT NULL DEFAULT now()
);
CREATE INDEX otp_challenges_phone_idx ON otp_challenges (phone, created_at DESC);

CREATE TABLE refresh_tokens (
    id          uuid PRIMARY KEY,
    family_id   uuid NOT NULL,
    user_id     uuid NOT NULL REFERENCES users (id) ON DELETE CASCADE,
    token_hash  text NOT NULL UNIQUE,
    device_id   text,
    expires_at  timestamptz NOT NULL,
    revoked_at  timestamptz,
    replaced_by uuid REFERENCES refresh_tokens (id),
    created_at  timestamptz NOT NULL DEFAULT now()
);
CREATE INDEX refresh_tokens_family_idx ON refresh_tokens (family_id);

CREATE TABLE devices (
    id           uuid PRIMARY KEY,
    user_id      uuid NOT NULL REFERENCES users (id) ON DELETE CASCADE,
    platform     text NOT NULL CHECK (platform IN ('android', 'ios')),
    fcm_token    text NOT NULL UNIQUE,
    app_version  text,
    last_seen_at timestamptz NOT NULL DEFAULT now()
);
CREATE INDEX devices_user_idx ON devices (user_id);

CREATE TABLE notifications (
    id         uuid PRIMARY KEY,
    user_id    uuid NOT NULL REFERENCES users (id) ON DELETE CASCADE,
    type       text NOT NULL,
    payload    jsonb NOT NULL DEFAULT '{}',
    pushed_at  timestamptz,
    read_at    timestamptz,
    created_at timestamptz NOT NULL DEFAULT now()
);
CREATE INDEX notifications_user_idx ON notifications (user_id, created_at DESC);
CREATE INDEX notifications_unpushed_idx ON notifications (created_at) WHERE pushed_at IS NULL;

CREATE TABLE knowledge_posts (
    id         uuid PRIMARY KEY,
    author_id  uuid REFERENCES users (id) ON DELETE SET NULL,
    topic      text NOT NULL,
    content    text NOT NULL CHECK (length(content) <= 10000),
    verified   boolean NOT NULL DEFAULT false,
    search     tsvector GENERATED ALWAYS AS (
        to_tsvector('simple', immutable_unaccent(topic || ' ' || content))
    ) STORED,
    created_at timestamptz NOT NULL DEFAULT now()
);
CREATE INDEX knowledge_posts_search_idx ON knowledge_posts USING gin (search);

CREATE TABLE app_releases (
    version_code       integer PRIMARY KEY,
    version_name       text NOT NULL,
    apk_key            text NOT NULL,
    sha256             text NOT NULL CHECK (sha256 ~ '^[0-9a-f]{64}$'),
    min_supported_code integer NOT NULL,
    notes_ar           text NOT NULL DEFAULT '',
    notes_fr           text NOT NULL DEFAULT '',
    released_at        timestamptz NOT NULL DEFAULT now(),
    CHECK (min_supported_code <= version_code)
);

CREATE TABLE ai_usage (
    id         bigserial PRIMARY KEY,
    user_id    uuid NOT NULL REFERENCES users (id) ON DELETE CASCADE,
    provider   text NOT NULL,
    tokens_in  integer NOT NULL,
    tokens_out integer NOT NULL,
    at         timestamptz NOT NULL DEFAULT now()
);
CREATE INDEX ai_usage_user_idx ON ai_usage (user_id, at DESC);

CREATE TABLE app_config (
    key   text PRIMARY KEY,
    value jsonb NOT NULL
);

CREATE TABLE audit_log (
    id        bigserial PRIMARY KEY,
    actor_id  uuid REFERENCES users (id) ON DELETE SET NULL,
    action    text NOT NULL,
    entity    text NOT NULL,
    entity_id text NOT NULL,
    data      jsonb NOT NULL DEFAULT '{}',
    at        timestamptz NOT NULL DEFAULT now()
);
CREATE INDEX audit_log_entity_idx ON audit_log (entity, entity_id);
