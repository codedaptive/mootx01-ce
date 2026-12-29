// RankedRow: one row the Ranker returns, with its final rank.

/// One row the Ranker returns: its slot index, id, score and 1-based final
/// rank in the selected order.
#[derive(Debug, Clone, PartialEq)]
pub struct RankedRow {
    pub index: usize,
    pub id: String,
    pub score: f32,
    pub rank: usize,
}
