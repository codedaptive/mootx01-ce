use super::RecallTraceItem;

impl RecallTraceItem {
    /// Bit 0 of `operational_bitmap`: the row was consumed by the two-source
    /// reward path.
    pub const FLAG_USED: i64 = 1 << 0;

    /// Create a new `RecallTraceItem`.
    ///
    /// `recalled_at` is an ISO8601 string (TEXT in SQLite). Score is
    /// optional — pass `None` for ordered-by-capture-time recalls that
    /// produce no similarity score.
    pub fn new(
        id: impl Into<String>,
        target: impl Into<String>,
        recalled_at: impl Into<String>,
        score: Option<f64>,
        operational_bitmap: i64,
    ) -> Self {
        Self {
            id: id.into(),
            target: target.into(),
            recalled_at: recalled_at.into(),
            score,
            operational_bitmap,
            // Attribution defaults to None; the recall coordinator fills it via
            // `with_attribution`.
            door: None,
            composition: None,
            lane_ranks: None,
        }
    }

    /// Return a copy carrying the lane-attribution trio (door, composition, lane ranks).
    /// The recall coordinator is the only production caller.
    pub fn with_attribution(
        mut self,
        door: Option<String>,
        composition: Option<String>,
        lane_ranks: Option<String>,
    ) -> Self {
        self.door = door;
        self.composition = composition;
        self.lane_ranks = lane_ranks;
        self
    }

    /// The fixed lane-key emission order for `lane_ranks`. The packed string is a
    /// cross-port conformance surface, so both ports must keep this order.
    pub const LANE_RANK_ORDER: [&'static str; 4] = ["locus", "bm25", "hamming", "dense"];

    /// Pack per-lane 1-based ranks into the canonical `lane_ranks` JSON
    /// string. Keys emit in `LANE_RANK_ORDER` (absent lanes skipped);
    /// an empty map returns `None`. Built by hand, not serde, because both
    /// ports must emit byte-identical strings for the same ranks and the
    /// keys are drawn from `LANE_RANK_ORDER` only (no escaping needed).
    pub fn pack_lane_ranks(ranks: &std::collections::HashMap<String, i64>) -> Option<String> {
        let mut parts: Vec<String> = Vec::new();
        for lane in Self::LANE_RANK_ORDER {
            if let Some(rank) = ranks.get(lane) {
                parts.push(format!("\"{lane}\":{rank}"));
            }
        }
        if parts.is_empty() {
            return None;
        }
        Some(format!("{{{}}}", parts.join(",")))
    }

    /// True when this trace row has been marked used (bit 0 set).
    ///
    /// Backed by bit 0 of `operational_bitmap`; there is no stored bool
    /// field on this struct — all boolean state lives in bitmap fields.
    pub fn used(&self) -> bool {
        self.operational_bitmap & Self::FLAG_USED != 0
    }

    /// Return a new `RecallTraceItem` with bit 0 of `operational_bitmap`
    /// set. All other fields and bits are preserved.
    ///
    /// This pure-value method applies the bitmap transformation so callers
    /// can construct the updated value to persist via their own storage layer.
    pub fn with_used(&self) -> Self {
        Self {
            operational_bitmap: self.operational_bitmap | Self::FLAG_USED,
            ..self.clone()
        }
    }
}
