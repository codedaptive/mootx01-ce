/// A record of one row returned by a recall operation.
///
/// `score` is `Option<f64>` (nullable REAL). `recalled_at` is stored as a
/// TEXT ISO8601 string in SQLite, the estate's canonical date storage format.
#[derive(Debug, Clone, PartialEq)]
pub struct RecallTraceItem {
    /// Stable identifier for this trace row.
    pub id: String,

    /// The recalled drawer's identifier.
    pub target: String,

    /// When the recall that produced this row was executed.
    /// Stored as TEXT ISO8601 in SQLite (fleet date-storage rule).
    pub recalled_at: String,

    /// Similarity score assigned by the recall, if available. `None`
    /// means the recall did not produce a score for this row.
    pub score: Option<f64>,

    /// Operational bitmap. Bit 0 = used. Bits 1–63 reserved.
    /// Defaults to 0 (unused).
    pub operational_bitmap: i64,

    // Lane attribution (schema v15). All nullable TEXT in SQLite: `None` for rows
    // written before v15 and for writers below the recall coordinator (the plain
    // locus recall verb has no door identity). No query text is ever stored.
    /// Door identity — the tool or recipe that issued the recall
    /// (e.g. "memory_search", "recall_precise", "recall_temporal").
    pub door: Option<String>,

    /// Composition identity — the lane composition active at trace time
    /// (e.g. "unionBest/matrixAware", a shaped preset name).
    pub composition: Option<String>,

    /// Per-lane 1-based rank of `target` at trace time, packed as JSON in
    /// fixed lane order via [`RecallTraceItem::pack_lane_ranks`]. An absent
    /// key means that lane did not surface the target.
    pub lane_ranks: Option<String>,
}
