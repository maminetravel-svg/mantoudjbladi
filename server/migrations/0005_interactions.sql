CREATE TABLE inspection_requests (
    id            uuid PRIMARY KEY,
    listing_id    uuid NOT NULL REFERENCES listings (id) ON DELETE CASCADE,
    buyer_id      uuid NOT NULL REFERENCES users (id) ON DELETE CASCADE,
    proposed_date date,
    note          text CHECK (length(note) <= 1000),
    status        request_status NOT NULL DEFAULT 'pending',
    created_at    timestamptz NOT NULL DEFAULT now(),
    decided_at    timestamptz
);
CREATE UNIQUE INDEX inspection_requests_one_pending ON inspection_requests (listing_id, buyer_id) WHERE status = 'pending';
CREATE INDEX inspection_requests_buyer_idx ON inspection_requests (buyer_id, created_at DESC);

CREATE TABLE pre_orders (
    id                    uuid PRIMARY KEY,
    listing_id            uuid NOT NULL REFERENCES listings (id) ON DELETE CASCADE,
    buyer_id              uuid NOT NULL REFERENCES users (id) ON DELETE CASCADE,
    quantity_kg           integer NOT NULL CHECK (quantity_kg > 0),
    price_per_kg_centimes bigint NOT NULL CHECK (price_per_kg_centimes >= 0),
    note                  text CHECK (length(note) <= 1000),
    status                request_status NOT NULL DEFAULT 'pending',
    created_at            timestamptz NOT NULL DEFAULT now(),
    decided_at            timestamptz
);
CREATE UNIQUE INDEX pre_orders_one_pending ON pre_orders (listing_id, buyer_id) WHERE status = 'pending';
CREATE INDEX pre_orders_buyer_idx ON pre_orders (buyer_id, created_at DESC);

-- "I'm interested" on Land/Equipment Offers and on any Wanted listing.
CREATE TABLE listing_inquiries (
    id           uuid PRIMARY KEY,
    listing_id   uuid NOT NULL REFERENCES listings (id) ON DELETE CASCADE,
    from_user_id uuid NOT NULL REFERENCES users (id) ON DELETE CASCADE,
    note         text CHECK (length(note) <= 1000),
    status       request_status NOT NULL DEFAULT 'pending',
    created_at   timestamptz NOT NULL DEFAULT now(),
    decided_at   timestamptz
);
CREATE UNIQUE INDEX listing_inquiries_one_pending ON listing_inquiries (listing_id, from_user_id) WHERE status = 'pending';
CREATE INDEX listing_inquiries_from_idx ON listing_inquiries (from_user_id, created_at DESC);

CREATE TABLE reviews (
    id                 uuid PRIMARY KEY,
    author_id          uuid NOT NULL REFERENCES users (id) ON DELETE CASCADE,
    subject_user_id    uuid REFERENCES users (id) ON DELETE CASCADE,
    subject_farmer_id  uuid REFERENCES farmer_profiles (id) ON DELETE CASCADE,
    related_request_id uuid NOT NULL,
    rating             smallint NOT NULL CHECK (rating BETWEEN 1 AND 5),
    comment            text CHECK (length(comment) <= 1000),
    created_at         timestamptz NOT NULL DEFAULT now(),
    CHECK ((subject_user_id IS NULL) <> (subject_farmer_id IS NULL)),
    UNIQUE (related_request_id, author_id)
);
CREATE INDEX reviews_subject_user_idx ON reviews (subject_user_id);
CREATE INDEX reviews_subject_farmer_idx ON reviews (subject_farmer_id);
