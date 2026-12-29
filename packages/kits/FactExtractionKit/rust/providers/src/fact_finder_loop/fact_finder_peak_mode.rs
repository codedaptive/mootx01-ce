//! `FactFinderPeakMode`: how the loop keeps peaks.
/// How peaks are kept: by height and prominence, or by z-score.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FactFinderPeakMode {
    Height,
    Zscore,
}
