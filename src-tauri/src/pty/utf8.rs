/// Turns a byte stream into text without breaking characters that arrive split
/// between two reads; an incomplete tail waits for the next chunk.
#[derive(Default)]
pub struct Utf8Chunker {
    pending: Vec<u8>,
}

impl Utf8Chunker {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn push(&mut self, bytes: &[u8]) -> String {
        self.pending.extend_from_slice(bytes);
        let mut out = String::with_capacity(self.pending.len());
        let mut rest: &[u8] = &self.pending;
        loop {
            match std::str::from_utf8(rest) {
                Ok(s) => {
                    out.push_str(s);
                    rest = &[];
                    break;
                }
                Err(e) => {
                    let (good, bad) = rest.split_at(e.valid_up_to());
                    out.push_str(std::str::from_utf8(good).unwrap_or_default());
                    match e.error_len() {
                        // Incomplete character at the end: keep it for the next push.
                        None => {
                            rest = bad;
                            break;
                        }
                        Some(n) => {
                            out.push(char::REPLACEMENT_CHARACTER);
                            rest = &bad[n..];
                        }
                    }
                }
            }
        }
        self.pending = rest.to_vec();
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plain_ascii_passes_through() {
        assert_eq!(Utf8Chunker::new().push(b"hello"), "hello");
    }

    #[test]
    fn polish_letter_split_between_chunks() {
        let bytes = "zażółć".as_bytes();
        let mut c = Utf8Chunker::new();
        // "ż" is 2 bytes starting at index 2; cut inside it.
        let first = c.push(&bytes[..3]);
        let second = c.push(&bytes[3..]);
        assert_eq!(first, "za");
        assert_eq!(format!("{first}{second}"), "zażółć");
    }

    #[test]
    fn emoji_split_into_single_bytes() {
        let bytes = "ok 🚀!".as_bytes();
        let mut c = Utf8Chunker::new();
        let joined: String = bytes.iter().map(|b| c.push(&[*b])).collect();
        assert_eq!(joined, "ok 🚀!");
    }

    #[test]
    fn invalid_bytes_become_replacement_char() {
        let mut c = Utf8Chunker::new();
        assert_eq!(c.push(&[b'a', 0xFF, b'b']), "a\u{FFFD}b");
    }
}
