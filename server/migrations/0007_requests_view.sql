-- Users who manage a Listing; mirrors domain::policy (keep in sync).
-- A Farmer's Listing: the Farmer's login, the Agent with the active Mandate,
-- or the Agent who registered a loginless Farmer with no active Mandate.
-- Any other Listing: its owner.
CREATE FUNCTION listing_managers(p_listing uuid) RETURNS SETOF uuid
    LANGUAGE sql STABLE AS $$
    SELECT l.owner_user_id FROM listings l WHERE l.id = p_listing AND l.farmer_id IS NULL
    UNION
    SELECT f.user_id FROM listings l JOIN farmer_profiles f ON f.id = l.farmer_id
    WHERE l.id = p_listing AND f.user_id IS NOT NULL
    UNION
    SELECT m.agent_id FROM listings l JOIN mandates m ON m.farmer_id = l.farmer_id AND m.status = 'active'
    WHERE l.id = p_listing
    UNION
    SELECT f.created_by_agent_id FROM listings l JOIN farmer_profiles f ON f.id = l.farmer_id
    WHERE l.id = p_listing AND f.user_id IS NULL AND f.created_by_agent_id IS NOT NULL
      AND NOT EXISTS (SELECT 1 FROM mandates m WHERE m.farmer_id = f.id AND m.status = 'active')
$$;

-- All requests on Listings, one row shape.
CREATE VIEW listing_requests AS
    SELECT id, 'inspection'::text AS type, listing_id, buyer_id AS from_user_id, status,
           NULL::integer AS quantity_kg, NULL::bigint AS price_per_kg_centimes, proposed_date,
           note, created_at, decided_at
    FROM inspection_requests
    UNION ALL
    SELECT id, 'pre_order', listing_id, buyer_id, status, quantity_kg, price_per_kg_centimes, NULL,
           note, created_at, decided_at
    FROM pre_orders
    UNION ALL
    SELECT id, 'inquiry', listing_id, from_user_id, status, NULL, NULL, NULL, note, created_at, decided_at
    FROM listing_inquiries;
