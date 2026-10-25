# PostgreSQL + PostGIS replaces MongoDB

The data is relational (users own listings, mandates link farmers and agents, requests link buyers and listings) and needs geo queries ("agents near me", map bounding boxes). PostgreSQL with PostGIS, accessed via sqlx compile-checked queries, fits better than MongoDB and removes the unused Prisma schema.
