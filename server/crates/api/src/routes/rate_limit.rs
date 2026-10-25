//! Rate limiting. Disabled only when `APP_ENV=test`.

use std::sync::Arc;

use governor::{clock::QuantaInstant, middleware::NoOpMiddleware};
use tower_governor::{
    GovernorLayer, governor::GovernorConfigBuilder, key_extractor::SmartIpKeyExtractor,
};

/// 20 req/s sustained per client IP with bursts of 60. Uses `X-Forwarded-For`
/// from Caddy, falling back to the peer address.
pub fn global()
-> GovernorLayer<SmartIpKeyExtractor, NoOpMiddleware<QuantaInstant>, axum::body::Body> {
    let config = GovernorConfigBuilder::default()
        .per_millisecond(50)
        .burst_size(60)
        .key_extractor(SmartIpKeyExtractor)
        .finish()
        .expect("valid governor config");
    GovernorLayer::new(Arc::new(config))
}

/// Sign-in endpoints: 5 requests per minute per IP (one every 12 s, burst 5).
pub fn auth() -> GovernorLayer<SmartIpKeyExtractor, NoOpMiddleware<QuantaInstant>, axum::body::Body>
{
    let config = GovernorConfigBuilder::default()
        .per_second(12)
        .burst_size(5)
        .key_extractor(SmartIpKeyExtractor)
        .finish()
        .expect("valid governor config");
    GovernorLayer::new(Arc::new(config))
}
