//! `trim_optional_whitespace`: the whitespace the lane's request reader
//! trims from header values.

/// `text` without leading and trailing SP (U+0020) and HTAB (U+0009), the
/// optional whitespace (OWS) of RFC 9110 section 5.6.3 (S-647). Every other
/// character stays, Unicode space separators and line breaks included.
pub(super) fn trim_optional_whitespace(text: &str) -> &str {
    text.trim_matches([' ', '\t'])
}

#[cfg(test)] #[path = "trim_optional_whitespace_tests.rs"] mod tests;
