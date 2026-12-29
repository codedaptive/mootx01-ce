use neuron_kit::DominantPeriod;

/// Rhythm recipe output: the dominant periods in the bit-activity series
/// and the length of the input series.
#[derive(Debug, Clone, PartialEq)]
pub struct RhythmOutput {
    pub periods: Vec<DominantPeriod>,
    /// Number of buckets in the input series.
    pub bucket_count: usize,
}
