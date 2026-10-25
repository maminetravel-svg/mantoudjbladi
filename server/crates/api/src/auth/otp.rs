//! One-time codes sent by SMS. Codes are stored as HMAC-SHA256 hashes.

use hmac::{Hmac, Mac};
use rand::Rng;
use sha2::Sha256;

pub const CODE_TTL_SECS: i64 = 5 * 60;
pub const MAX_ATTEMPTS: i16 = 5;
pub const RESEND_COOLDOWN_SECS: i64 = 60;
pub const MAX_PER_PHONE_PER_HOUR: i64 = 5;

pub fn generate_code() -> String {
    format!("{:06}", rand::rng().random_range(0..1_000_000))
}

fn mac(secret: &[u8], phone: &str, code: &str) -> Hmac<Sha256> {
    let mut m = Hmac::<Sha256>::new_from_slice(secret).expect("hmac accepts any key length");
    m.update(phone.as_bytes());
    m.update(b"|");
    m.update(code.as_bytes());
    m
}

pub fn hash_code(secret: &[u8], phone: &str, code: &str) -> String {
    hex::encode(mac(secret, phone, code).finalize().into_bytes())
}

/// Constant-time comparison of `code` against a stored hash.
pub fn verify_code(secret: &[u8], phone: &str, code: &str, stored_hex: &str) -> bool {
    let Ok(stored) = hex::decode(stored_hex) else {
        return false;
    };
    mac(secret, phone, code).verify_slice(&stored).is_ok()
}

pub fn sms_text(locale: &str, code: &str) -> String {
    match locale {
        "fr" => format!("Mantoudj Bladi : votre code est {code}. Ne le partagez avec personne."),
        _ => format!("منتوج بلادي: رمز التحقق هو {code}. لا تشاركه مع أي أحد."),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn codes_are_six_digits() {
        for _ in 0..100 {
            let c = generate_code();
            assert_eq!(c.len(), 6);
            assert!(c.bytes().all(|b| b.is_ascii_digit()));
        }
    }

    #[test]
    fn hash_round_trip_is_bound_to_phone() {
        let h = hash_code(b"secret", "+213550000000", "123456");
        assert!(verify_code(b"secret", "+213550000000", "123456", &h));
        assert!(!verify_code(b"secret", "+213550000000", "123457", &h));
        assert!(!verify_code(b"secret", "+213550000001", "123456", &h));
        assert!(!verify_code(b"other", "+213550000000", "123456", &h));
    }
}
