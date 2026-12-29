//! The walk-recall ladder's Stage 2 composition: `run` passes it to precise recall.

/// Stage 2 composition. "hamming+text" is the conservative choice (cascade study § 5).
/// It covers factual queries (hamming-dominant) and paraphrase-leaning queries
/// (text-dominant) without choosing a winner in advance.
pub const STAGE2_COMPOSITION: &str = "hamming+text";
