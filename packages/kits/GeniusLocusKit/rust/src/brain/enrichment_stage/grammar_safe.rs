// brain/enrichment_stage/grammar_safe.rs — the trailer-grammar-safe form of a
// frame label, shared by the trailer and the ssc_facts builder.

/// Lowercases a frame label and truncates at the first comma (the trailer
/// grammar separates PAIRS with commas).
pub(super) fn grammar_safe(label: &str) -> String {
    label
        .to_lowercase()
        .split(',')
        .next()
        .unwrap_or("")
        .trim()
        .to_string()
}
