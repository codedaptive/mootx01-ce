use crate::row::RowId;

/// A single (RowId, score) pair from a recall primitive.
///
/// The score's meaning is per-primitive: cosine for vector recall,
/// Hamming-distance (inverted) for fingerprint recall, BM25 for
/// text recall. Composition primitives (RRF, MMR) normalize across
/// scoring scales.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RecallScore {
    /// Row this score belongs to.
    pub row_id: RowId,
    /// Per-primitive score value in a normalized [0, 1] range after
    /// composition. Raw primitive scores may exceed 1.0 (e.g. BM25);
    /// normalization is the caller's responsibility.
    pub score: f32,
}
