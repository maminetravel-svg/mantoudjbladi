use std::sync::Arc;

use sqlx::PgPool;

use crate::Config;

#[derive(Clone)]
pub struct AppState {
    pub db: PgPool,
    pub config: Arc<Config>,
}
