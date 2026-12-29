// PoolRow: one frame-admissible candidate row the pool may take.

/// One frame-admissible candidate row the pool may take.
#[derive(Debug, Clone, PartialEq)]
pub struct PoolRow {
    /// The row's id.
    pub id: String,
    /// The row's 1-based rank in each lane that listed it (keys of
    /// `LANE_RANK_KEYS`; an unlisted lane is absent or 0).
    pub lane_ranks: std::collections::HashMap<String, usize>,
    /// The raw score (`final` before normalisation).
    pub raw: f32,
}

impl PoolRow {
    /// The best (lowest) positive lane rank, or `usize::MAX` when no lane
    /// listed the row.
    pub fn best_lane_rank(&self) -> usize {
        self.lane_ranks.values().copied().filter(|r| *r > 0).min().unwrap_or(usize::MAX)
    }
}
