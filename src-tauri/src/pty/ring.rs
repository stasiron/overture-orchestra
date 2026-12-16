/// Default scrollback kept per session for re-attaching terminals.
pub const RING_CAPACITY: usize = 512 * 1024;

/// Keeps the last `cap` bytes of output, always cut on a character boundary.
pub struct Ring {
    cap: usize,
    buf: String,
}

impl Ring {
    pub fn new(cap: usize) -> Self {
        Self {
            cap,
            buf: String::new(),
        }
    }

    pub fn push(&mut self, s: &str) {
        self.buf.push_str(s);
        // Trim with some slack so a full ring does not copy itself on every push.
        if self.buf.len() > self.cap + self.cap / 4 {
            let start = tail_start(&self.buf, self.cap);
            self.buf.drain(..start);
        }
    }

    pub fn snapshot(&self) -> String {
        self.buf[tail_start(&self.buf, self.cap)..].to_string()
    }
}

/// Byte index where the last `cap` bytes begin, moved forward to a char boundary.
fn tail_start(s: &str, cap: usize) -> usize {
    let mut i = s.len().saturating_sub(cap);
    while !s.is_char_boundary(i) {
        i += 1;
    }
    i
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_everything_under_capacity() {
        let mut r = Ring::new(16);
        r.push("abc");
        r.push("def");
        assert_eq!(r.snapshot(), "abcdef");
    }

    #[test]
    fn keeps_only_the_tail_over_capacity() {
        let mut r = Ring::new(4);
        for s in ["ab", "cd", "ef", "gh", "ij"] {
            r.push(s);
        }
        assert_eq!(r.snapshot(), "ghij");
    }

    #[test]
    fn cuts_on_char_boundary() {
        let mut r = Ring::new(3);
        r.push("aąę"); // a=1 byte, ą=2, ę=2 → last 3 bytes start inside "ą"
        assert_eq!(r.snapshot(), "ę");
        assert!(r.snapshot().len() <= 3);
    }

    #[test]
    fn buffer_stays_bounded() {
        let mut r = Ring::new(100);
        for _ in 0..1000 {
            r.push("ł0123456789");
        }
        assert!(r.buf.len() <= 125 + 11);
        assert!(r.snapshot().len() <= 100);
    }
}
