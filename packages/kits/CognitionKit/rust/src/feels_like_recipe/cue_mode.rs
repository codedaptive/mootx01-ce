use std::collections::HashSet;

use neuron_kit::{BLOCK_CONCEPT, BLOCK_STRUCTURE, BLOCK_TEMPORAL};

/// Which facet of the anchor to match on: the three recalls one cue affords.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CueMode {
    /// Structurally alike but conceptually different — "feels like this".
    FeelsLike,
    /// Same concept, different structure — "about this".
    AboutThis,
    /// Same period, different concept — "from then".
    FromThen,
}

impl CueMode {
    /// (match_blocks, differ_blocks) for this cue.
    pub(super) fn blocks(self) -> (HashSet<u8>, HashSet<u8>) {
        let one = |b: u8| -> HashSet<u8> { [b].into_iter().collect() };
        match self {
            CueMode::FeelsLike => (one(BLOCK_STRUCTURE), one(BLOCK_CONCEPT)),
            CueMode::AboutThis => (one(BLOCK_CONCEPT), one(BLOCK_STRUCTURE)),
            CueMode::FromThen => (one(BLOCK_TEMPORAL), one(BLOCK_CONCEPT)),
        }
    }
}
