// query_precision/distinctive_tokens.rs
//
// The `distinctive_tokens` function.

use std::collections::BTreeSet;

use super::stopwords::STOPWORDS;

/// The query's DISTINCTIVE tokens, case-folded: a token is distinctive when it
/// carries a digit (a number) or is a proper noun (its ORIGINAL casing has an
/// uppercase letter AND it is not in the STOPWORDS list). Returned case-folded
/// to match the candidate's folded token set.
///
/// Stopwords are excluded BEFORE the uppercase check so sentence-initial
/// function words ("What", "Who", "The") are not incorrectly classified as
/// distinctive proper nouns. A stopword that contains a digit is still treated
/// as distinctive (e.g. a hypothetical stopword with a numeral).
pub fn distinctive_tokens(s: &str) -> BTreeSet<String> {
    // Split the ORIGINAL string (casing preserved) so proper-noun detection
    // can see the uppercase letters.
    let mut out = BTreeSet::new();
    for token in s.split(|c: char| !c.is_alphanumeric()).filter(|t| !t.is_empty()) {
        let lower = token.to_lowercase();
        let has_digit = token.chars().any(|c| c.is_numeric());
        let has_upper = token.chars().any(|c| c.is_uppercase());
        // Exclude stopwords from the uppercase-proper-noun test: sentence-initial
        // words like "What" / "Who" / "The" are NOT distinctive. A token that
        // contains a digit bypasses the stopword check (numeric tokens are always
        // distinctive regardless of the stopword list).
        let is_stopword = STOPWORDS.contains(&lower.as_str());
        if has_digit || (has_upper && !is_stopword) {
            out.insert(lower);
        }
    }
    out
}
