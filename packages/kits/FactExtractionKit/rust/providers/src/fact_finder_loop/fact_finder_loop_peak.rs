//! `FactFinderLoopPeak`: a kept peak of the first wave.
/// A kept peak: its kind, its index into the first wave, and its score there.
#[derive(Clone, Debug, PartialEq)]
pub struct FactFinderLoopPeak {
    pub kind: String,
    pub window: usize,
    pub score: f64,
}
