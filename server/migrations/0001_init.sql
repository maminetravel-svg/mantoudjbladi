CREATE EXTENSION IF NOT EXISTS postgis;
CREATE EXTENSION IF NOT EXISTS pg_trgm;
CREATE EXTENSION IF NOT EXISTS unaccent;

CREATE TYPE user_role      AS ENUM ('farmer', 'agent', 'buyer');
CREATE TYPE listing_kind   AS ENUM ('crop', 'land', 'equipment');
CREATE TYPE listing_intent AS ENUM ('offer', 'wanted');
CREATE TYPE deal_type      AS ENUM ('sale', 'rent', 'partnership');
CREATE TYPE moderation     AS ENUM ('pending', 'approved', 'rejected', 'archived');
CREATE TYPE crop_stage     AS ENUM ('seeds', 'growth', 'flowering', 'ready', 'harvested');
CREATE TYPE request_status AS ENUM ('pending', 'accepted', 'rejected', 'completed', 'cancelled');
CREATE TYPE mandate_status AS ENUM ('requested', 'active', 'declined', 'ended');

-- Immutable wrapper so unaccent can be used in generated columns and indexes.
CREATE FUNCTION immutable_unaccent(text) RETURNS text
    LANGUAGE sql IMMUTABLE PARALLEL SAFE STRICT
    AS $$ SELECT public.unaccent('public.unaccent', $1) $$;

CREATE FUNCTION set_updated_at() RETURNS trigger LANGUAGE plpgsql AS $$
BEGIN
    NEW.updated_at = now();
    RETURN NEW;
END $$;
