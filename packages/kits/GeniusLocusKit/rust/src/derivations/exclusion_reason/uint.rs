// uint.rs: the canonical decimal rule of a reason's text grammar.

/// A canonical decimal: ASCII digits only, no sign, no leading zero, in the
/// `i64` range. Every integer in a reason's text grammar (exclusion clause
/// ranges, `qualification-scope-v1:`) goes through this; `str::parse` alone
/// reads `+0`, `-0` and `012`. Integers inside a JSON reason body are read by
/// `received_json`'s integer rule instead.
pub(crate) fn uint(text: &str) -> Option<i64> {
    let bytes = text.as_bytes();
    if bytes.is_empty() || !bytes.iter().all(u8::is_ascii_digit) || (bytes.len() > 1 && bytes[0] == b'0') { return None; }
    text.parse().ok()
}
