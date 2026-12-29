//! The walk-recall ladder's Stage 1 preset: `run` passes it to shaped recall.

/// Stage 1 preset. session_hybrid is recency-aware and cheap, and covers the
/// "I just filed this" query class (cascade study § 5).
pub const STAGE1_PRESET: &str = "session_hybrid";
