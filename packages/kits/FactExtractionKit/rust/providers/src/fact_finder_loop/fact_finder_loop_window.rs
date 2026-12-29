//! `FactFinderLoopWindow`: a word range.
/// A word range `[lo, hi)`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct FactFinderLoopWindow {
    pub lo: usize,
    pub hi: usize,
}
