//! `OnnxGraphSet::fall_back`.

use corpus_kit::encoder::{ComputePlacement, EncoderError, PlacementUnit};
use model_runtime_kit::process_policy::note_if_waiting;

use crate::fall_back_moving::Moving;

use super::OnnxGraphSet;

impl OnnxGraphSet {
    pub(super) fn fall_back(&self, reason: String, generation: u64) -> Result<(), EncoderError> {
        if note_if_waiting(self.refusal_rule, self.note_refusal) {
            return Err(EncoderError::EngineRefused(reason));
        }
        {
            let mut state = self.lock();
            if state.generation != generation { return Ok(()); }
            state.sessions.clear();
            state.generation += 1;
            state.fall_back.begin();
        }
        let moving = Moving::new(&self.state);
        let loaded = self.choose_rung(PlacementUnit::Gpu);
        let mut state = self.lock();
        moving.end(&mut state);
        let mut loaded = loaded?;
        // The engine's refusal first; when the GPU refused too (the set is on the CPU), its reason follows.
        let reason = match &loaded.placement.fallback_reason {
            Some(gpu) => format!("{reason}; then {gpu}"),
            None => reason,
        };
        loaded.placement = ComputePlacement::fallback(loaded.placement.unit, loaded.placement.provider.clone(), reason);
        self.install(&mut state, loaded);
        state.last_reattempt = Some(crate::reattempt_clock::now());
        Ok(())
    }
}

#[cfg(test)]
#[path = "fall_back_tests.rs"]
mod tests;
