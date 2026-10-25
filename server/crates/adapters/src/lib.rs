//! Integrations with outside services, each behind a trait so providers can be swapped.

pub mod ai;
pub mod google;
pub mod push;
pub mod sms;
