// context_synthesizer/top_patterns.rs
//
// The `top_patterns` function, with its private helper `STOPWORDS`.

use crate::hybrid_recall::DrawerRow;
use std::collections::BTreeMap;

use super::tokens;
use super::is_bare_year_or_numeric::is_bare_year_or_numeric;

/// Standard English stopwords excluded from pattern extraction. High-frequency
/// function words and date literals provide no semantic signal and would
/// otherwise dominate the pattern list when present in a corpus.
///
/// This set must match the other port byte-for-byte so conformance vectors
/// produce identical output.
const STOPWORDS: &[&str] = &[
    "this", "that", "with", "from", "they", "them", "their", "there",
    "were", "have", "been", "will", "would", "could", "should", "about",
    "when", "then", "than", "also", "into", "your", "more", "some",
    "what", "which", "these", "those", "just", "like", "over", "such",
    "only", "very", "even", "most", "both", "each", "here", "after",
    "well", "back", "much", "many", "make", "time", "know", "take",
    "long", "made", "come", "want", "used", "same", "need",
];

/// Top-N patterns. Frequency descending, ties broken by first
/// appearance, final tiebreak by token string.
///
/// Excludes stopwords and bare numeric strings (including years)
/// so high-frequency function words and date literals do not dominate
/// the pattern list.
pub fn top_patterns(rows: &[DrawerRow], max_count: usize) -> Vec<String> {
    let mut counts: BTreeMap<String, usize> = BTreeMap::new();
    let mut first_seen: BTreeMap<String, usize> = BTreeMap::new();
    let mut order = 0usize;
    for row in rows {
        for token in tokens(&row.content) {
            if token.chars().count() < 4 {
                continue;
            }
            // Skip stopwords and bare numeric strings (including years).
            if STOPWORDS.contains(&token.as_str()) || is_bare_year_or_numeric(&token) {
                continue;
            }
            *counts.entry(token.clone()).or_insert(0) += 1;
            first_seen.entry(token.clone()).or_insert_with(|| {
                let v = order;
                order += 1;
                v
            });
        }
    }
    let mut keys: Vec<String> = counts.keys().cloned().collect();
    keys.sort_by(|lhs, rhs| {
        let cl = counts.get(lhs).copied().unwrap_or(0);
        let cr = counts.get(rhs).copied().unwrap_or(0);
        if cl != cr {
            return cr.cmp(&cl);
        }
        let fl = first_seen.get(lhs).copied().unwrap_or(usize::MAX);
        let fr = first_seen.get(rhs).copied().unwrap_or(usize::MAX);
        if fl != fr {
            return fl.cmp(&fr);
        }
        lhs.cmp(rhs)
    });
    keys.into_iter().take(max_count).collect()
}
