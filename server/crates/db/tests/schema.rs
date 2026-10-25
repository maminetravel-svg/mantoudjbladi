//! Schema invariants. Each test gets a fresh database with migrations applied.

use sqlx::PgPool;

async fn seed_farmer_and_agents(
    pool: &PgPool,
) -> (sqlx::types::Uuid, sqlx::types::Uuid, sqlx::types::Uuid) {
    sqlx::query("INSERT INTO wilayas (code, name_ar, name_fr) VALUES (9, 'البليدة', 'Blida')")
        .execute(pool)
        .await
        .unwrap();
    let agent = |phone: &'static str| async move {
        sqlx::query_scalar::<_, sqlx::types::Uuid>(
            "INSERT INTO users (id, phone, role) VALUES (gen_random_uuid(), $1, 'agent') RETURNING id",
        )
        .bind(phone)
        .fetch_one(pool)
        .await
        .unwrap()
    };
    let a1 = agent("+213550000001").await;
    let a2 = agent("+213550000002").await;
    let farmer: sqlx::types::Uuid = sqlx::query_scalar(
        "INSERT INTO farmer_profiles (id, created_by_agent_id, display_name, wilaya_code)
         VALUES (gen_random_uuid(), $1, 'Ali', 9) RETURNING id",
    )
    .bind(a1)
    .fetch_one(pool)
    .await
    .unwrap();
    (farmer, a1, a2)
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn only_one_active_mandate_per_farmer(pool: PgPool) {
    let (farmer, a1, a2) = seed_farmer_and_agents(&pool).await;
    let insert = |agent| {
        sqlx::query(
            "INSERT INTO mandates (id, farmer_id, agent_id, status) VALUES (gen_random_uuid(), $1, $2, 'active')",
        )
        .bind(farmer)
        .bind(agent)
        .execute(&pool)
    };
    insert(a1).await.unwrap();
    let err = insert(a2).await.unwrap_err();
    assert!(
        err.to_string().contains("mandates_one_active_per_farmer"),
        "{err}"
    );
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn crop_offer_requires_farmer(pool: PgPool) {
    let (_, a1, _) = seed_farmer_and_agents(&pool).await;
    let err = sqlx::query(
        "INSERT INTO listings (id, kind, intent, owner_user_id, title, wilaya_code)
         VALUES (gen_random_uuid(), 'crop', 'offer', $1, 'Tomatoes', 9)",
    )
    .bind(a1)
    .execute(&pool)
    .await
    .unwrap_err();
    assert!(err.to_string().contains("check constraint"), "{err}");
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn equipment_cannot_be_partnership(pool: PgPool) {
    let (_, a1, _) = seed_farmer_and_agents(&pool).await;
    sqlx::query("INSERT INTO equipment_types (key, name_ar, name_fr) VALUES ('tractors', 'جرارات', 'Tracteurs')")
        .execute(&pool)
        .await
        .unwrap();
    let id: sqlx::types::Uuid = sqlx::query_scalar(
        "INSERT INTO listings (id, kind, intent, owner_user_id, title, wilaya_code)
         VALUES (gen_random_uuid(), 'equipment', 'offer', $1, 'Tractor', 9) RETURNING id",
    )
    .bind(a1)
    .fetch_one(&pool)
    .await
    .unwrap();
    let err = sqlx::query(
        "INSERT INTO equipment_details (listing_id, equipment_type_id, deal_type) VALUES ($1, 1, 'partnership')",
    )
    .bind(id)
    .execute(&pool)
    .await
    .unwrap_err();
    assert!(err.to_string().contains("check constraint"), "{err}");
}

#[sqlx::test(migrator = "db::MIGRATOR")]
async fn search_column_is_generated(pool: PgPool) {
    let (farmer, a1, _) = seed_farmer_and_agents(&pool).await;
    sqlx::query(
        "INSERT INTO listings (id, kind, intent, owner_user_id, farmer_id, title, description, wilaya_code)
         VALUES (gen_random_uuid(), 'crop', 'offer', $1, $2, 'Pommes de terre', 'récolte été', 9)",
    )
    .bind(a1)
    .bind(farmer)
    .execute(&pool)
    .await
    .unwrap();
    let n: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM listings WHERE search @@ to_tsquery('simple', immutable_unaccent('recolte'))",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(n, 1);
}
