//! `OnnxGraphSet::reattempt_lists`.

use corpus_kit::encoder::{ComputePlacement, EncoderError};

use super::{GraphState, OnnxGraphSet};

impl OnnxGraphSet {
    pub(super) fn reattempt_lists<P, S>(&self, lists: impl IntoIterator<Item = P>,
        mut load: impl FnMut(&P) -> Result<Result<S, String>, EncoderError>,
        mut install: impl FnMut(&mut GraphState, P, S)) {
        for list in lists {
            let Ok(created) = load(&list) else { return };
            let mut state = self.lock();
            // S-659 (C-1): a load that finishes after a concurrent death installs nothing and leaves the placement.
            if self.gate.dead_reason().is_some() { return; }
            match created {
                Ok(session) => return install(&mut state, list, session),
                Err(reason) => {
                    state.placement = ComputePlacement::fallback(state.placement.unit, state.placement.provider.clone(), reason);
                }
            }
        }
    }
}

#[cfg(test)]
#[path = "onnx_graph_set_reattempt_lists_tests.rs"]
mod tests;
