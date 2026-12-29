//! `s6_quote_if_needed`: the S6 text-cell quoter.

use super::SEP;

/// Quote an S6 text cell when it contains the separator sequence, a
/// double-quote, a LF or CR, or a leading or trailing U+0020 (no other
/// White_Space triggers it). Inside the quotes, a LF, a lone CR or a CRLF
/// pair each render as the two-character `\n`; a backslash is not escaped.
/// Embedded double-quotes render as `""`; other content is left as-is.
pub fn s6_quote_if_needed(s: &str) -> String {
    let needs_quoting = s.contains(SEP)
        || s.contains('"')
        || s.contains('\n')
        || s.contains('\r')
        || s.starts_with(' ')
        || s.ends_with(' ');
    if !needs_quoting {
        return s.to_string();
    }
    // Unreachable: "" has no trigger, so it returns unquoted above. Both ports write it bare.
    if s.is_empty() {
        return "\"\"".to_string();
    }
    let escaped = s
        .replace("\r\n", "\\n")
        .replace('\r', "\\n")
        .replace('\n', "\\n")
        .replace('"', "\"\"");
    format!("\"{}\"", escaped)
}
