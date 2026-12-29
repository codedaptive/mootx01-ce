//! Self-reference query detection for the speaker-aware boost.

// MARK: - Self-reference query detection

/// Detect whether `query` references the assistant's own prior statements.
///
/// Conservative: only the clearest English self-reference patterns trigger the
/// speaker-aware boost. Misses are acceptable (the boost is not required to be
/// comprehensive); false positives are the bigger concern since they would boost
/// MCP-authored content for unrelated queries. Pattern set is deterministic and
/// locale-fixed (English only).
pub fn is_self_reference_query(query: &str) -> bool {
    let lower = query.to_lowercase();
    // Second-person assistant reference patterns.
    let patterns: &[&str] = &[
        "what did you say",
        "you said",
        "you mentioned",
        "you told me",
        "you wrote",
        "you noted",
        "your response",
        "your answer",
        "your earlier",
        "your previous",
        "you earlier",
        "you previously",
        "you just",
        "what you said",
        "what you wrote",
        "as you said",
        "as you mentioned",
    ];
    patterns.iter().any(|p| lower.contains(p))
}
