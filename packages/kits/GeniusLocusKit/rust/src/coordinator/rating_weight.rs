//! `RATING_WEIGHT`: Weight of the end-of-day tournament rating term in the matrix-aware score: a
//! small additive reward, `RATING_WEIGHT × rating`, per candidate that holds a `recall_ratings`
//! row.

/// Weight of the end-of-day tournament rating term in the matrix-aware
/// score: a small additive reward, `RATING_WEIGHT × rating`, per candidate
/// that holds a `recall_ratings` row. Zero when no row exists, so a fresh
/// estate scores byte-identically to one that has never run a tournament.
pub const RATING_WEIGHT: f32 = 0.1;
