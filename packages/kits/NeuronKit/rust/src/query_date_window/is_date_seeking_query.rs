// query_date_window/is_date_seeking_query.rs
//
// The `is_date_seeking_query` function.

/// True when the query ASKS FOR a date rather than stating one. Deterministic
/// scan over token trigrams and bigrams.
pub fn is_date_seeking_query(query: &str) -> bool {
    let tokens: Vec<String> = query
        .split_whitespace()
        .map(|t| t.to_lowercase().trim_matches(|c: char| ".,!?;:()'\"".contains(c)).to_string())
        .collect();
    if tokens.len() >= 3 {
        for w in tokens.windows(3) {
            if w[0] == "how" && w[1] == "long" && w[2] == "ago" {
                return true;
            }
        }
    }
    for w in tokens.windows(2) {
        let (a, b) = (w[0].as_str(), w[1].as_str());
        if a == "when" && matches!(b, "did" | "was" | "will" | "is") {
            return true;
        }
        if matches!(a, "what" | "which") && matches!(b, "date" | "day" | "year" | "month") {
            return true;
        }
    }
    false
}
