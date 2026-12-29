//! `FactFinderLoopBlock`: the merged shrink results of one kind.
/// Overlapping or touching shrink results of one kind: scalar offsets `[start, end)`,
/// word range `[lo, hi)` and how many results it holds.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FactFinderLoopBlock {
    pub kind: String,
    pub start: usize,
    pub end: usize,
    pub lo: usize,
    pub hi: usize,
    pub targets: usize,
}
