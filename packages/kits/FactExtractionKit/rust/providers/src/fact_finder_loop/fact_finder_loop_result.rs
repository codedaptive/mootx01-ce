//! `FactFinderLoopResult`: every step's output of one `run`.
use super::{FactFinderLoopBlock, FactFinderLoopPayload, FactFinderLoopPeak, FactFinderLoopShrink, FactFinderLoopWindow, FactFinderLoopWord};
use std::collections::BTreeMap;

/// Every step's output of one `run`. `left_out` maps each left-out kind that
/// has a block to its target count.
#[derive(Clone, Debug, PartialEq)]
pub struct FactFinderLoopResult {
    pub words: Vec<FactFinderLoopWord>,
    pub first_wave: Vec<FactFinderLoopWindow>,
    pub peaks: Vec<FactFinderLoopPeak>,
    pub shrink: Vec<FactFinderLoopShrink>,
    pub blocks: Vec<FactFinderLoopBlock>,
    pub left_out: BTreeMap<String, usize>,
    pub payloads: Vec<FactFinderLoopPayload>,
}
