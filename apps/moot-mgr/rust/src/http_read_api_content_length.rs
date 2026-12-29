//! The Content-Length value check `read_request` applies: an invalid value gets no response.

use super::trim_ows::trim_ows;

/// The declared length when `value` is RFC 9110 `1*DIGIT` (section 8.6) after SP
/// and HTAB are trimmed from both ends, else `None`: empty, a sign, an inner space,
/// any non-ASCII-digit character (U+00A0, U+0665, LF) or a value above `i64::MAX`.
/// Parsed by hand because `str::parse` accepts a leading `+`; the bound is Swift's
/// `Int`, so both ports refuse the same values as LoopbackHTTP's `ContentLength.parse`.
pub(super) fn parse_content_length(value: &str) -> Option<usize> {
    let digits = trim_ows(value);
    if digits.is_empty() {
        return None;
    }
    let mut length: i64 = 0;
    for byte in digits.bytes() {
        if !byte.is_ascii_digit() {
            return None;
        }
        length = length.checked_mul(10)?.checked_add(i64::from(byte - b'0'))?;
    }
    usize::try_from(length).ok()
}
