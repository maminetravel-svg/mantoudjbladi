//! Algerian mobile numbers, normalized to E.164 (`+213` + 9 digits).

/// Normalizes user input like `0550 12 34 56`, `550123456`, `00213550123456`
/// or `+213 550-123-456` to `+213550123456`. Only mobile prefixes 5/6/7 are
/// accepted, since OTP needs a phone that receives SMS.
pub fn normalize_dz_mobile(input: &str) -> Option<String> {
    let digits: String = input
        .chars()
        .filter(|c| !matches!(c, ' ' | '-' | '.' | '(' | ')'))
        .collect();
    let national = if let Some(rest) = digits.strip_prefix("+213") {
        rest
    } else if let Some(rest) = digits.strip_prefix("00213") {
        rest
    } else if let Some(rest) = digits.strip_prefix('0') {
        rest
    } else {
        &digits
    };
    let national = national.strip_prefix('0').unwrap_or(national);
    let valid = national.len() == 9
        && national.bytes().all(|b| b.is_ascii_digit())
        && matches!(national.as_bytes()[0], b'5' | b'6' | b'7');
    valid.then(|| format!("+213{national}"))
}

/// `https://wa.me/213…` link for a normalized E.164 number.
pub fn whatsapp_url(e164: &str) -> String {
    format!("https://wa.me/{}", e164.trim_start_matches('+'))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_common_formats() {
        for input in [
            "0550123456",
            "550123456",
            "+213550123456",
            "00213550123456",
            "+213 550-12-34-56",
            "0550 12 34 56",
            "+2130550123456",
        ] {
            assert_eq!(
                normalize_dz_mobile(input).as_deref(),
                Some("+213550123456"),
                "{input}"
            );
        }
        assert_eq!(
            normalize_dz_mobile("0661000000").as_deref(),
            Some("+213661000000")
        );
        assert_eq!(
            normalize_dz_mobile("0770000000").as_deref(),
            Some("+213770000000")
        );
    }

    #[test]
    fn rejects_landlines_and_garbage() {
        for input in [
            "021123456",
            "0250123456",
            "05501234",
            "05501234567",
            "abc",
            "",
            "+33612345678",
        ] {
            assert_eq!(normalize_dz_mobile(input), None, "{input}");
        }
    }

    #[test]
    fn builds_whatsapp_links() {
        assert_eq!(whatsapp_url("+213550123456"), "https://wa.me/213550123456");
    }
}
