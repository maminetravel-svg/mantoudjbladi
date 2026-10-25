//! Extracts the 11-character video ID from the YouTube URL shapes people paste.

fn is_id(s: &str) -> bool {
    s.len() == 11
        && s.bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
}

/// Returns the video ID for watch, short, embed, live, mobile and `youtu.be`
/// links, or a bare ID.
pub fn video_id(input: &str) -> Option<String> {
    let s = input.trim();
    if is_id(s) {
        return Some(s.to_owned());
    }
    let rest = s
        .strip_prefix("https://")
        .or_else(|| s.strip_prefix("http://"))
        .unwrap_or(s);
    let rest = rest
        .strip_prefix("www.")
        .or_else(|| rest.strip_prefix("m."))
        .unwrap_or(rest);
    let rest = rest.strip_prefix("music.").unwrap_or(rest);
    let (host, path) = rest.split_once('/')?;
    let (path, query) = path.split_once('?').unwrap_or((path, ""));
    let candidate = match host {
        "youtu.be" => path.split('/').next(),
        "youtube.com" | "youtube-nocookie.com" => {
            let mut parts = path.split('/');
            match parts.next() {
                Some("watch") => query.split('&').find_map(|kv| kv.strip_prefix("v=")),
                Some("shorts" | "embed" | "live" | "v") => parts.next(),
                _ => None,
            }
        }
        _ => None,
    }?;
    let candidate = candidate.split(['#', '&']).next()?;
    is_id(candidate).then(|| candidate.to_owned())
}

#[cfg(test)]
mod tests {
    use super::video_id;

    #[test]
    fn accepts_common_shapes() {
        let id = Some("dQw4w9WgXcQ".to_owned());
        for url in [
            "https://www.youtube.com/watch?v=dQw4w9WgXcQ",
            "https://youtube.com/watch?v=dQw4w9WgXcQ&t=42s",
            "https://www.youtube.com/watch?feature=share&v=dQw4w9WgXcQ",
            "http://m.youtube.com/watch?v=dQw4w9WgXcQ",
            "https://youtu.be/dQw4w9WgXcQ",
            "https://youtu.be/dQw4w9WgXcQ?si=abc123",
            "https://www.youtube.com/shorts/dQw4w9WgXcQ",
            "https://www.youtube.com/embed/dQw4w9WgXcQ",
            "https://www.youtube-nocookie.com/embed/dQw4w9WgXcQ",
            "https://www.youtube.com/live/dQw4w9WgXcQ?feature=share",
            "youtube.com/watch?v=dQw4w9WgXcQ",
            "  dQw4w9WgXcQ  ",
        ] {
            assert_eq!(video_id(url), id, "{url}");
        }
    }

    #[test]
    fn rejects_other_links() {
        for url in [
            "https://vimeo.com/123456789",
            "https://www.youtube.com/@MantoudjBladi",
            "https://www.youtube.com/watch?v=short",
            "https://evil.com/watch?v=dQw4w9WgXcQ",
            "https://youtube.com.evil.com/watch?v=dQw4w9WgXcQ",
            "",
        ] {
            assert_eq!(video_id(url), None, "{url}");
        }
    }
}
