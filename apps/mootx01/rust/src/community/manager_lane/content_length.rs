//! `content_length`: the manager lane's Content-Length value parser.

/// The length a Content-Length value declares: `Some` when `value` is one or
/// more ASCII digits `0`-`9` (no sign, no other character) whose number fits
/// a signed 64-bit integer (the Swift twin's `Int` bound) and a `usize`;
/// `None` for an empty value, a sign, any other character, or overflow.
/// Leading zeros are allowed, so `005` reads as 5. The caller trims SP and
/// HTAB from the header value first; this function trims nothing.
pub(super) fn content_length(value: &str) -> Option<usize> {
    if value.is_empty() || !value.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }
    usize::try_from(value.parse::<i64>().ok()?).ok()
}

#[cfg(test)] #[path = "content_length_tests.rs"] mod tests;
