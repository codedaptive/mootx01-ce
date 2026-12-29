//! [`content_length`]: the declared body length of a request head, refusing a
//! Content-Length the Swift twin `HTTPServer.legacyCollapsedRequest` refuses.

/// The body length a head declares, from the `(name, raw value)` pairs of
/// `head_lines::head_lines`: `Some(0)` when no field is named Content-Length
/// (ASCII case ignored), `Some(n)` when every such field holds `n`, `None` to
/// refuse the head.
///
/// Matches the Swift port's `HTTPServer.legacyCollapsedRequest` with
/// `ContentLength.parse`: each value, trimmed of SP and HTAB only, must be
/// RFC 9110 `1*DIGIT` within `i64`; a sign, an inner space, any other character
/// or an overflow refuses. Repeated fields must parse to the same length, so
/// "40" and "040" agree.
pub(super) fn content_length(fields: &[(&str, &str)]) -> Option<usize> {
    let mut declared: Option<i64> = None;
    for (_, value) in fields
        .iter()
        .filter(|(name, _)| name.eq_ignore_ascii_case("content-length"))
    {
        let length = parse_value(value)?;
        if declared.is_some_and(|earlier| earlier != length) {
            return None;
        }
        declared = Some(length);
    }
    usize::try_from(declared.unwrap_or(0)).ok()
}

/// One Content-Length value as a length: SP and HTAB trimmed from both ends,
/// then one or more ASCII digits whose value fits in `i64`. `None` otherwise.
fn parse_value(value: &str) -> Option<i64> {
    let digits = serving_lib::trim_ows(value);
    if digits.is_empty() {
        return None;
    }
    digits.bytes().try_fold(0i64, |length, byte| {
        if !byte.is_ascii_digit() {
            return None;
        }
        length.checked_mul(10)?.checked_add(i64::from(byte - b'0'))
    })
}
