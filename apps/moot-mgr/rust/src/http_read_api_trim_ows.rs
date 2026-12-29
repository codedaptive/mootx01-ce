//! The header optional-whitespace trim shared by `read_request` and the Origin and Host checks.

/// `s` with leading and trailing optional whitespace removed. Header OWS is SP
/// (U+0020) and HTAB (U+0009) only (RFC 9110 section 5.6.3, S-672), so CR, LF,
/// U+00A0, U+2028, U+3000 and every other whitespace stay part of the value, and
/// the Origin and Host checks refuse a loopback name that carries them. Swift's
/// LoopbackHTTP trims the same two characters.
pub(super) fn trim_ows(s: &str) -> &str {
    s.trim_matches([' ', '\t'])
}
