// Canonical recall vocabulary: RecallScore, DistanceBreakdown,
// RecallResult, RowProjection.
//
// These four types are the canonical Rust equivalents here in
// substrate-types.
//
// RowId is a u128. RowProjection carries its bitmap triple as u64;
// Row and RowBitmaps use i64 columns.

mod recall_score;
mod recall_score_impl;
mod distance_breakdown;
mod distance_breakdown_impl;
mod default_for_distance_breakdown;
mod recall_result;
mod recall_result_impl;
mod row_projection;
mod row_projection_impl;

pub use distance_breakdown::DistanceBreakdown;
pub use recall_result::RecallResult;
pub use recall_score::RecallScore;
pub use row_projection::RowProjection;

#[cfg(test)]
mod tests;
