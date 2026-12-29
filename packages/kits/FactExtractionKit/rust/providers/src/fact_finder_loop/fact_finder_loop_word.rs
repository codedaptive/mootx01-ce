//! `FactFinderLoopWord`: one word of the memory's text.
/// One word: scalar offsets `[start, end)` into the memory's text.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FactFinderLoopWord {
    pub start: usize,
    pub end: usize,
}
