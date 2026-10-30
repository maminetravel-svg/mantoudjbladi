//! `cargo run -p db --bin seed` — run migrations and seed reference data.

use anyhow::Context;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let url = std::env::var("DATABASE_URL").context("DATABASE_URL is not set")?;
    let pool = db::connect(&url).await?;
    db::MIGRATOR.run(&pool).await?;

    // Embedded so the binary also works inside the Docker image.
    let communes = include_str!("../../../../seed-data/wilayas-communes.txt");
    let admin_phone = std::env::var("SEED_ADMIN_PHONE").ok();
    db::seed::run(&pool, communes, admin_phone.as_deref()).await?;

    println!("seed complete");
    Ok(())
}
