// context_synthesizer/make_recommendations.rs
//
// The `make_recommendations` function.

/// Recommendations from the top patterns; neutral fallback if none.
pub fn make_recommendations(patterns: &[String]) -> Vec<String> {
    if patterns.is_empty() {
        return vec![
            "No dominant pattern detected; consider broadening the recall frame.".to_string(),
        ];
    }
    patterns
        .iter()
        .map(|p| format!("Explore further evidence about '{}'.", p))
        .collect()
}
