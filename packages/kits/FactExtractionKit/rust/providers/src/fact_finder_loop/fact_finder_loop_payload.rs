//! `FactFinderLoopPayload`: one extractor input and its flags.
use super::FactFinderLoopWindow;

// FactFinderLoopPayload flags, assigned bits: 0 oversize, 1 over_targets.
pub(super) const OVERSIZE: i64 = 1 << 0;
pub(super) const OVER_TARGETS: i64 = 1 << 1;

/// One extractor input: one kind's blocks (`pieces`, their word ranges),
/// their texts joined by `JOINER`, the rendered prompt's token count and the
/// target count.
#[derive(Clone, Debug, PartialEq)]
pub struct FactFinderLoopPayload {
    pub kind: String,
    pub pieces: Vec<FactFinderLoopWindow>,
    pub text: String,
    pub input_tokens: usize,
    pub targets: usize,
    pub(super) flags: i64,
}

impl FactFinderLoopPayload {
    /// Its input tokens exceed `payload_budget`.
    pub fn oversize(&self) -> bool {
        self.flags & OVERSIZE != 0
    }

    /// Its targets exceed `max_targets`.
    pub fn over_targets(&self) -> bool {
        self.flags & OVER_TARGETS != 0
    }
}
