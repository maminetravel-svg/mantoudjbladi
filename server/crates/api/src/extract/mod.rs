//! Request extractors shared by handlers.

mod auth;
mod body;
mod pagination;

pub use auth::AuthUser;
pub use body::ApiJson;
pub use pagination::{Page, Pagination};
