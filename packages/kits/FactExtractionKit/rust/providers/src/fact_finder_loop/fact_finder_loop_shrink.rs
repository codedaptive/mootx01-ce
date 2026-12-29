//! `FactFinderLoopShrink`: one peak's shrink.
use super::FactFinderLoopAsk;

/// One peak's shrink: every range asked, in order, and the range it kept.
#[derive(Clone, Debug, PartialEq)]
pub struct FactFinderLoopShrink {
    pub kind: String,
    pub window: usize,
    pub asks: Vec<FactFinderLoopAsk>,
    pub result: FactFinderLoopAsk,
}
