//! `OnnxGraphSet::reattempt_start`.

use std::time::Duration;

use corpus_kit::encoder::PlacementUnit;

use crate::engine_reattempt_due::reattempt_due;
use super::OnnxGraphSet;

impl OnnxGraphSet {
    /// Whether an engine re-attempt starts now (`reattempt_due`), decided
    /// under the state lock and setting the clock to `now()` when it starts,
    /// so a call within `REATTEMPT_SECONDS` of the last start does not start
    /// another; one after that interval can. A dead set starts none: false,
    /// with `now` never called and nothing touched, and its next call is
    /// `ModelDead` (S-659).
    pub(super) fn reattempt_start(&self, now: impl FnOnce() -> Duration) -> bool {
        let mut state = self.lock();
        // Dead is final: no clock read, no stamp, whatever `reattempt_due` would say.
        if self.gate.dead_reason().is_some() { return false; }
        let now = now();
        let due = reattempt_due(self.requested == PlacementUnit::NeuralEngine,
            state.placement.unit == PlacementUnit::NeuralEngine,
            state.last_reattempt.map(|last| now.saturating_sub(last)));
        if due { state.last_reattempt = Some(now); }
        due
    }
}

#[cfg(test)]
#[path = "onnx_graph_set_reattempt_start_tests.rs"]
mod tests;
