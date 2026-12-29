//! `DenseMetric`: the umbrella lane-dispatch metric and its convenience constants.

use super::*;

/// Umbrella lane-dispatch metric. Selects between binary and float dense
/// lanes at the protocol boundary.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum DenseMetric {
    Binary(BinaryMetric),
    Float(FloatMetric),
}

impl DenseMetric {
    /// Convenience: Hamming binary metric.
    pub const HAMMING: DenseMetric = DenseMetric::Binary(BinaryMetric::Hamming);
    /// Convenience: Jaccard binary metric.
    pub const JACCARD: DenseMetric = DenseMetric::Binary(BinaryMetric::Jaccard);
    /// Convenience: cosine float metric.
    pub const COSINE: DenseMetric = DenseMetric::Float(FloatMetric::Cosine);
    /// Convenience: L2 float metric.
    pub const L2: DenseMetric = DenseMetric::Float(FloatMetric::L2);
    /// Convenience: dot-product float metric.
    pub const DOT: DenseMetric = DenseMetric::Float(FloatMetric::Dot);

    /// Returns `true` if this metric operates on binary (Engram) vectors.
    pub fn is_binary(self) -> bool {
        matches!(self, DenseMetric::Binary(_))
    }

    /// Returns `true` if this metric operates on float32 or int8 vectors.
    pub fn is_float(self) -> bool {
        matches!(self, DenseMetric::Float(_))
    }
}
