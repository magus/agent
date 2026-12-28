/// How many characters each output stream keeps.
pub(super) const KEPT_CHARACTERS: usize = 20_000;
/// Enough bytes for that many characters, plus one split at the start.
const KEPT_BYTES: usize = KEPT_CHARACTERS * 4 + 4;

/// The end of an output stream, where a command usually prints its result or error.
#[derive(Default)]
pub(super) struct OutputTail {
    bytes: Vec<u8>,
    dropped: bool,
}

impl OutputTail {
    pub fn push(&mut self, chunk: &[u8]) {
        self.bytes.extend_from_slice(chunk);
        // Drop the start only occasionally, so a chatty command does not move memory on every read.
        if self.bytes.len() > KEPT_BYTES * 2 {
            self.bytes.drain(..self.bytes.len() - KEPT_BYTES);
            self.dropped = true;
        }
    }

    /// The kept text, and whether anything before it was dropped.
    pub fn text(&self) -> (String, bool) {
        let text = String::from_utf8_lossy(&self.bytes);
        let extra = text.chars().count().saturating_sub(KEPT_CHARACTERS);
        let kept = text.chars().skip(extra).collect();
        (kept, self.dropped || extra > 0)
    }
}
