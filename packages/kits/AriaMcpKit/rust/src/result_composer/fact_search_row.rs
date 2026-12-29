//! `FactSearchRow`, one S4 fact-search row.

/// One fact row for the S4 fact-search surface (§11.7).
pub struct FactSearchRow {
    pub fact_id: String,
    pub subject: String,
    pub predicate: String,
    pub object: String,
    /// Source drawer UUID, or None for a freestanding assertion (renders `-`).
    pub source_drawer_id: Option<String>,
    pub filed_at: String,
}
