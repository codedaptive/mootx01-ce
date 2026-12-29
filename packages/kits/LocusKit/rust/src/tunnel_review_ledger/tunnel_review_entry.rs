/// One endorsement or objection: who, when (canonical ISO-8601 UTC
/// whole seconds), and under which contradiction-tier lens
/// (1 typed / 2 lexical-structural / 3 lexical-value).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TunnelReviewEntry {
    /// Reviewer identity, e.g. "apple-onboard", "claude",
    /// "dream-adjudicator@1". The model FAMILY used by the review-queue
    /// diversity bonus is the prefix before the first '-' or ':'.
    pub by: String,
    /// Canonical ISO-8601 UTC timestamp (whole seconds). Kept as a
    /// string: the canonical format sorts lexicographically in
    /// chronological order, so recency comparisons never re-parse.
    pub at_iso: String,
    /// Contradiction-tier lens judged.
    pub tier: i64,
}
