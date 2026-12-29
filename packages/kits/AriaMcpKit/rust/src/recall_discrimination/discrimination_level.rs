//! `DiscriminationLevel`: how well a ranked recall result separates its top hit.

/// How well a ranked recall result separates its top hit from the rest.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DiscriminationLevel {
    /// Fewer than two results — nothing to compare.
    Single,
    /// Top result is clearly separated from the second (topGap >= HIGH_MARGIN).
    High,
    /// Partial separation — some evidence of a best hit.
    Medium,
    /// Top results are within epsilon — the list is effectively unranked.
    Low,
    /// Query had distinctive tokens (numbers or proper nouns) but no candidate
    /// contained any of them — the recall set is a confident non-match.
    /// Set by the caller (recipe_tools) after applying the containment gate;
    /// `classify` never emits this variant.
    NotFound,
}
