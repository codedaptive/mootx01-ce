//! `FactTimelineRow`, one S4 fact-timeline row.

/// One fact row for the S4 fact-timeline surface (§11.7).
pub struct FactTimelineRow {
    pub filed_at: String,
    /// Lifecycle label: "active", "retired(B)", "retired(C)", "unknown(<raw>)".
    pub lifecycle: String,
    pub fact_id: String,
    pub subject: String,
    pub predicate: String,
    pub object: String,
    /// Source drawer UUID, or None for a freestanding assertion.
    pub source_drawer_id: Option<String>,
}
