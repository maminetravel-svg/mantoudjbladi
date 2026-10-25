CREATE TABLE media (
    id            uuid PRIMARY KEY,
    owner_user_id uuid,
    storage_key   text NOT NULL,
    width         integer NOT NULL,
    height        integer NOT NULL,
    blurhash      text,
    bytes         integer NOT NULL,
    variants      jsonb NOT NULL DEFAULT '{}',
    created_at    timestamptz NOT NULL DEFAULT now()
);

CREATE TABLE users (
    id              uuid PRIMARY KEY,
    phone           text NOT NULL UNIQUE CHECK (phone ~ '^\+[1-9][0-9]{7,14}$'),
    google_sub      text UNIQUE,
    display_name    text,
    avatar_media_id uuid REFERENCES media (id) ON DELETE SET NULL,
    role            user_role, -- NULL until onboarding is complete
    wilaya_code     smallint REFERENCES wilayas (code),
    commune_id      integer REFERENCES communes (id),
    location        geography(Point, 4326),
    locale          text NOT NULL DEFAULT 'ar' CHECK (locale IN ('ar', 'fr')),
    is_admin        boolean NOT NULL DEFAULT false,
    admin_level     smallint NOT NULL DEFAULT 0 CHECK (admin_level BETWEEN 0 AND 2),
    is_blocked      boolean NOT NULL DEFAULT false,
    notification_prefs jsonb NOT NULL DEFAULT '{}',
    created_at      timestamptz NOT NULL DEFAULT now(),
    updated_at      timestamptz NOT NULL DEFAULT now(),
    deleted_at      timestamptz,
    CHECK (is_admin OR admin_level = 0)
);
CREATE INDEX users_role_wilaya_idx ON users (role, wilaya_code) WHERE deleted_at IS NULL;
CREATE INDEX users_location_idx ON users USING gist (location);
CREATE TRIGGER users_updated_at BEFORE UPDATE ON users FOR EACH ROW EXECUTE FUNCTION set_updated_at();

ALTER TABLE media ADD FOREIGN KEY (owner_user_id) REFERENCES users (id) ON DELETE SET NULL;

-- A Farmer may have no login (user_id NULL) when registered by an Agent.
CREATE TABLE farmer_profiles (
    id                  uuid PRIMARY KEY,
    user_id             uuid UNIQUE REFERENCES users (id) ON DELETE SET NULL,
    created_by_agent_id uuid REFERENCES users (id) ON DELETE SET NULL,
    display_name        text NOT NULL,
    phone               text CHECK (phone ~ '^\+[1-9][0-9]{7,14}$'),
    wilaya_code         smallint NOT NULL REFERENCES wilayas (code),
    commune_id          integer REFERENCES communes (id),
    location            geography(Point, 4326),
    bio                 text,
    trust_score         smallint NOT NULL DEFAULT 0,
    deals_completed     integer NOT NULL DEFAULT 0,
    client_ref          uuid UNIQUE,
    created_at          timestamptz NOT NULL DEFAULT now(),
    updated_at          timestamptz NOT NULL DEFAULT now(),
    CHECK (user_id IS NOT NULL OR created_by_agent_id IS NOT NULL)
);
CREATE INDEX farmer_profiles_agent_idx ON farmer_profiles (created_by_agent_id);
CREATE INDEX farmer_profiles_phone_idx ON farmer_profiles (phone);
CREATE TRIGGER farmer_profiles_updated_at BEFORE UPDATE ON farmer_profiles FOR EACH ROW EXECUTE FUNCTION set_updated_at();

CREATE TABLE agent_profiles (
    user_id           uuid PRIMARY KEY REFERENCES users (id) ON DELETE CASCADE,
    service_radius_km smallint NOT NULL DEFAULT 50 CHECK (service_radius_km BETWEEN 1 AND 500),
    bio               text,
    verified          boolean NOT NULL DEFAULT false
);

CREATE TABLE mandates (
    id             uuid PRIMARY KEY,
    farmer_id      uuid NOT NULL REFERENCES farmer_profiles (id) ON DELETE CASCADE,
    agent_id       uuid NOT NULL REFERENCES users (id) ON DELETE CASCADE,
    status         mandate_status NOT NULL DEFAULT 'requested',
    commission_pct numeric(4, 2) CHECK (commission_pct BETWEEN 0 AND 50),
    requested_at   timestamptz NOT NULL DEFAULT now(),
    decided_at     timestamptz,
    ended_at       timestamptz
);
-- One active Agent per Farmer.
CREATE UNIQUE INDEX mandates_one_active_per_farmer ON mandates (farmer_id) WHERE status = 'active';
-- At most one open request between the same pair.
CREATE UNIQUE INDEX mandates_one_open_request ON mandates (farmer_id, agent_id) WHERE status = 'requested';
CREATE INDEX mandates_agent_idx ON mandates (agent_id, status);
