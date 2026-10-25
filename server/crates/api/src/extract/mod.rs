//! Request extractors shared by handlers.

mod auth;
mod pagination;

pub use auth::AuthUser;
pub use pagination::{Page, Pagination};
