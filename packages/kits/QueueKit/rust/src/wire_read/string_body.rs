// string_body: the raw bytes of one JSON string, for `scan`.

/// The raw bytes between the quote at `start` and its closing quote, and the
/// index after the closing quote (or the end of the text when unterminated).
pub(super) fn string_body(bytes: &[u8], start: usize) -> (&[u8], usize) {
    let mut i = start + 1;
    while i < bytes.len() {
        match bytes[i] {
            b'\\' => i += 2,
            b'"' => return (&bytes[start + 1..i], i + 1),
            _ => i += 1,
        }
    }
    (&bytes[(start + 1).min(bytes.len())..], bytes.len())
}
