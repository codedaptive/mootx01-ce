//! `FactFinderLoopAsk`: one scored word range of a shrink.
/// One scored word range of a shrink: the score is the shrink's kind's.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FactFinderLoopAsk {
    pub lo: usize,
    pub hi: usize,
    pub score: f64,
}
