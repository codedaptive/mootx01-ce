//! `normalize_value`, the S1/S2/S4/S5 field-value normalization.

/// Normalize a field value for use in S1/S2/S4/S5 rows:
///   - embedded newlines (CR/LF/CRLF) → single space
///   - whitespace runs → one space (trim leading/trailing)
///   - literal U+00B7 middle-dot → `-` (prevents separator injection)
///
/// S6 tabular values are EXEMPT from this normalization — they use
/// the S6 quoter (`s6_quote_if_needed`) instead.
pub fn normalize_value(raw: &str) -> String {
    // Replace newline variants with a space before collapsing whitespace.
    let replaced = raw
        .replace("\r\n", " ")
        .replace('\r', " ")
        .replace('\n', " ")
        .replace('\u{00B7}', "-");
    // Collapse whitespace runs and trim.
    replaced
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}
