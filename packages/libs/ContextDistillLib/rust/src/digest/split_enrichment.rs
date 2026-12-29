//! `split_enrichment`: a distilled record split into rendering body and trailer.

use crate::python_text::is_python_whitespace;
use super::find_trailer::find_trailer;

/// Split a distilled record into its rendering body and grammar-v1 trailer
/// (Python `split_enrichment` with `TRAILER_RE`, DOTALL).
///
/// The trailer is `(*[ ... ]*)` preceded by whitespace and optionally followed
/// by trailing whitespace.
///
/// ## Edge cases
/// - No trailer → returns `(text.strip(), "")`.
/// - The interior matches newlines, as DOTALL does.
pub fn split_enrichment(distilled: &str) -> (String, String) {
    match find_trailer(distilled) {
        None => (distilled.trim_matches(is_python_whitespace).to_string(), String::new()),
        Some((match_start_cp, trailer_text)) => {
            // body = distilled[:match.start()].rstrip()
            let chars: Vec<char> = distilled.chars().collect();
            let body_chars = &chars[..match_start_cp];
            let body: String = crate::python_text::py_rstrip(body_chars).iter().collect();
            // trailer = match.group("trailer").strip()
            let trailer: String = trailer_text.trim_matches(is_python_whitespace).to_string();
            (body, trailer)
        }
    }
}
