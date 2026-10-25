CREATE TABLE crop_types (
    id           serial PRIMARY KEY,
    key          text NOT NULL UNIQUE,
    name_ar      text NOT NULL,
    name_fr      text NOT NULL,
    emoji        text,
    icon_media_id uuid REFERENCES media (id) ON DELETE SET NULL,
    sort         smallint NOT NULL DEFAULT 0,
    active       boolean NOT NULL DEFAULT true
);

CREATE TABLE equipment_types (
    id           serial PRIMARY KEY,
    key          text NOT NULL UNIQUE,
    name_ar      text NOT NULL,
    name_fr      text NOT NULL,
    emoji        text,
    icon_media_id uuid REFERENCES media (id) ON DELETE SET NULL,
    sort         smallint NOT NULL DEFAULT 0,
    active       boolean NOT NULL DEFAULT true
);

CREATE TABLE listings (
    id                 uuid PRIMARY KEY,
    kind               listing_kind NOT NULL,
    intent             listing_intent NOT NULL,
    owner_user_id      uuid NOT NULL REFERENCES users (id) ON DELETE CASCADE,
    farmer_id          uuid REFERENCES farmer_profiles (id) ON DELETE CASCADE,
    posted_by_agent_id uuid REFERENCES users (id) ON DELETE SET NULL,
    title              text NOT NULL CHECK (length(title) BETWEEN 3 AND 120),
    description        text NOT NULL DEFAULT '' CHECK (length(description) <= 5000),
    wilaya_code        smallint NOT NULL REFERENCES wilayas (code),
    commune_id         integer REFERENCES communes (id),
    location           geography(Point, 4326),
    price_dzd_centimes bigint CHECK (price_dzd_centimes >= 0),
    price_unit         text CHECK (price_unit IN ('per_kg', 'total', 'per_month', 'per_day', 'per_hectare')),
    negotiable         boolean NOT NULL DEFAULT true,
    status             moderation NOT NULL DEFAULT 'pending',
    rejection_reason   text,
    cover_media_id     uuid REFERENCES media (id) ON DELETE SET NULL,
    youtube_video_ids  text[] NOT NULL DEFAULT '{}'
        CHECK (array_length(youtube_video_ids, 1) IS NULL OR array_length(youtube_video_ids, 1) <= 5),
    search             tsvector GENERATED ALWAYS AS (
        to_tsvector('simple', immutable_unaccent(title || ' ' || description))
    ) STORED,
    client_ref         uuid UNIQUE,
    created_at         timestamptz NOT NULL DEFAULT now(),
    updated_at         timestamptz NOT NULL DEFAULT now(),
    approved_at        timestamptz,
    -- A Crop Offer always belongs to a Farmer.
    CHECK (NOT (kind = 'crop' AND intent = 'offer') OR farmer_id IS NOT NULL),
    CHECK ((price_dzd_centimes IS NULL) = (price_unit IS NULL))
);
CREATE INDEX listings_feed_idx ON listings (kind, intent, status, created_at DESC);
CREATE INDEX listings_wilaya_idx ON listings (wilaya_code, kind, status);
CREATE INDEX listings_owner_idx ON listings (owner_user_id, created_at DESC);
CREATE INDEX listings_farmer_idx ON listings (farmer_id);
CREATE INDEX listings_location_idx ON listings USING gist (location);
CREATE INDEX listings_search_idx ON listings USING gin (search);
CREATE INDEX listings_title_trgm_idx ON listings USING gin (title gin_trgm_ops);
CREATE TRIGGER listings_updated_at BEFORE UPDATE ON listings FOR EACH ROW EXECUTE FUNCTION set_updated_at();

CREATE TABLE crop_details (
    listing_id            uuid PRIMARY KEY REFERENCES listings (id) ON DELETE CASCADE,
    crop_type_id          integer NOT NULL REFERENCES crop_types (id),
    stage                 crop_stage,
    planting_date         date,
    expected_harvest      date,
    estimated_quantity_kg integer CHECK (estimated_quantity_kg > 0),
    market_target         text,
    CHECK (expected_harvest IS NULL OR planting_date IS NULL OR expected_harvest >= planting_date)
);
CREATE INDEX crop_details_type_idx ON crop_details (crop_type_id);

CREATE TABLE land_details (
    listing_id    uuid PRIMARY KEY REFERENCES listings (id) ON DELETE CASCADE,
    area_m2       integer CHECK (area_m2 > 0),
    deal_type     deal_type NOT NULL,
    water_source  text[] NOT NULL DEFAULT '{}',
    soil          text,
    has_documents boolean NOT NULL DEFAULT false,
    features      text[] NOT NULL DEFAULT '{}'
);

CREATE TABLE equipment_details (
    listing_id        uuid PRIMARY KEY REFERENCES listings (id) ON DELETE CASCADE,
    equipment_type_id integer NOT NULL REFERENCES equipment_types (id),
    deal_type         deal_type NOT NULL CHECK (deal_type <> 'partnership'),
    condition         text CHECK (condition IN ('new', 'used_good', 'used_fair', 'needs_repair')),
    year              smallint CHECK (year BETWEEN 1950 AND 2100)
);

CREATE TABLE listing_media (
    listing_id uuid NOT NULL REFERENCES listings (id) ON DELETE CASCADE,
    media_id   uuid NOT NULL REFERENCES media (id) ON DELETE CASCADE,
    position   smallint NOT NULL,
    PRIMARY KEY (listing_id, media_id),
    UNIQUE (listing_id, position)
);
