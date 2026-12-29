use crate::row::RowId;

use super::RecallScore;

impl RecallScore {
    /// Pair a row with its score. No normalization is applied.
    pub fn new(row_id: RowId, score: f32) -> Self {
        Self { row_id, score }
    }
}
