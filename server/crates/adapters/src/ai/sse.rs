//! Minimal Server-Sent Events reader: yields each event's `data` payload.

use futures::{Stream, StreamExt, stream};

use super::AiError;

/// Turns a byte stream into the `data:` payloads of its events (multi-line
/// data joined with `\n`). Comments and other fields are ignored.
pub fn data_events<S>(bytes: S) -> impl Stream<Item = Result<String, AiError>> + Send + 'static
where
    S: Stream<Item = Result<bytes::Bytes, reqwest::Error>> + Send + Unpin + 'static,
{
    // Buffer raw bytes: a multi-byte character (Arabic!) may span two chunks,
    // so only complete events are decoded.
    stream::unfold(
        (bytes, Vec::<u8>::new(), false),
        |(mut bytes, mut buf, mut done)| async move {
            loop {
                if let Some(end) = buf.windows(2).position(|w| w == b"\n\n") {
                    let raw: Vec<u8> = buf.drain(..end + 2).collect();
                    let raw = String::from_utf8_lossy(&raw);
                    let data: Vec<&str> = raw
                        .lines()
                        .filter_map(|l| l.strip_prefix("data:"))
                        .map(|d| d.strip_prefix(' ').unwrap_or(d))
                        .collect();
                    if data.is_empty() {
                        continue;
                    }
                    return Some((Ok(data.join("\n")), (bytes, buf, done)));
                }
                if done {
                    return None;
                }
                match bytes.next().await {
                    Some(Ok(chunk)) => buf.extend(chunk.iter().filter(|&&b| b != b'\r')),
                    Some(Err(e)) => return Some((Err(AiError::Transport(e)), (bytes, buf, true))),
                    None => {
                        // Flush a final event that lacks the trailing blank line.
                        if buf.iter().all(u8::is_ascii_whitespace) {
                            return None;
                        }
                        buf.extend_from_slice(b"\n\n");
                        done = true;
                    }
                }
            }
        },
    )
}

#[cfg(test)]
pub(crate) fn from_text(
    text: &'static str,
) -> impl Stream<Item = Result<bytes::Bytes, reqwest::Error>> + Send + Unpin + 'static {
    // Split awkwardly to exercise buffering across chunks.
    let chunks: Vec<_> = text
        .as_bytes()
        .chunks(7)
        .map(|c| Ok(bytes::Bytes::copy_from_slice(c)))
        .collect();
    stream::iter(chunks)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn splits_events_across_chunks() {
        let events: Vec<_> = data_events(from_text(
            ": comment\n\nevent: a\ndata: {\"x\":1}\n\ndata: line1\ndata: line2\n\nretry: 5\n\n",
        ))
        .map(|r| r.unwrap())
        .collect()
        .await;
        assert_eq!(events, ["{\"x\":1}", "line1\nline2"]);
    }

    #[tokio::test]
    async fn keeps_multibyte_text_split_across_chunks_and_flushes_tail() {
        let events: Vec<_> = data_events(from_text("data: سقي الطماطم صباحا\r\n\r\ndata: tail"))
            .map(|r| r.unwrap())
            .collect()
            .await;
        assert_eq!(events, ["سقي الطماطم صباحا", "tail"]);
    }
}
