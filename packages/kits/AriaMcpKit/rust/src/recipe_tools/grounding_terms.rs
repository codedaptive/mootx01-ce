//! `grounding_terms`: the distinctive grounding terms of a free-text query,
//! with the stopword list only it reads.

/// Stopwords excluded from grounding-term extraction: question scaffolding
/// and function words that would match nearly every memory and destroy the
/// cue's selectivity. Deliberately small — an over-eager list starts eating
/// content words. MUST stay byte-identical to Swift `groundingStopwords` in
/// RecipeTools.swift.
const GROUNDING_STOPWORDS: &[&str] = &[
    "the", "and", "for", "are", "was", "were", "has", "have", "had",
    "did", "does", "not", "with", "that", "this", "from", "they",
    "their", "them", "then", "than", "there", "these", "those", "you",
    "your", "what", "when", "where", "which", "who", "whom", "why",
    "how", "will", "would", "could", "should", "about", "been", "being",
    "into", "over", "under", "after", "before", "between", "during",
    "any", "all", "each", "most", "some", "such", "can", "may", "might",
    "must", "shall", "its", "his", "her", "him", "she", "our", "out",
    "but", "per", "via", "also", "just", "only", "very", "much", "more",
];

/// Extracts the distinctive grounding terms from a free-text query:
/// alphanumeric runs, lowercased (content matching is case-insensitive),
/// dropping stopwords and short fragments (< 3 chars unless
/// they carry a digit — "42" or "3b" are distinctive, "at" is not),
/// deduplicated in first-appearance order, capped at 12 terms so a pasted
/// paragraph cannot degenerate into an unbounded OR. Deterministic pure
/// function of the query — MUST stay behavior-identical to Swift
/// `groundingTerms(from:)` in RecipeTools.swift.
pub fn grounding_terms(query: &str) -> Vec<String> {
    let mut seen = std::collections::HashSet::new();
    let mut terms: Vec<String> = Vec::new();
    for raw in query.split(|c: char| !c.is_alphanumeric()) {
        if raw.is_empty() {
            continue;
        }
        let token = raw.to_lowercase();
        let has_digit = token.chars().any(|c| c.is_numeric());
        if token.chars().count() < 3 && !has_digit {
            continue;
        }
        if GROUNDING_STOPWORDS.contains(&token.as_str()) {
            continue;
        }
        if !seen.insert(token.clone()) {
            continue;
        }
        terms.push(token);
        if terms.len() == 12 {
            break;
        }
    }
    terms
}
