//! `BinaryMetric`: the binary-lane distance metric.

/// Binary distance metric. All arithmetic is integer-only — no floats
/// on the binary path.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum BinaryMetric {
    /// Popcount of XOR. Range 0..=256 for 256-bit engrams.
    Hamming,
    /// Jaccard distance. `BruteForceIndex` serves it; `MIHIndex` rejects
    /// every non-Hamming binary metric at search time.
    Jaccard,
}
