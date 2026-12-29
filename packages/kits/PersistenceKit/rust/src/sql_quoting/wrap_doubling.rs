//! `wrap_doubling`: the wrap-and-double step both quoters share.

/// `text` wrapped in `quote`, with every `quote` char written twice.
pub(super) fn wrap_doubling(quote: char, text: &str) -> String {
    // Two for the wrapping quotes; doubled quotes may grow it further.
    let mut out = String::with_capacity(text.len() + 2);
    out.push(quote);
    for ch in text.chars() {
        out.push(ch);
        if ch == quote {
            out.push(ch);
        }
    }
    out.push(quote);
    out
}
