//! `OnnxGraphSet::reattempt_engine`.

use corpus_kit::encoder::{ComputePlacement, PlacementUnit};
use model_runtime_kit::compile_ahead::NOT_COMPILED_AT_USE_REASON;
use model_runtime_kit::process_policy::note_if_waiting;
use model_runtime_kit::{ModelCompiledEntry, ModelComputeUnit, RungFailure};
use model_runtime_kit_providers::{onnx_compiled_entry_from_default, rung_unit};

use super::rung_failure_of::rung_failure_of;
use super::{creation_text, Loaded, OnnxGraphSet};

impl OnnxGraphSet {
    pub(super) fn reattempt_engine(&self) {
        if !self.reattempt_start(crate::reattempt_clock::now) { return; }
        let probe = self.ladder.smallest();
        self.reattempt_lists([ModelComputeUnit::NeuralEngine], |unit| {
            if onnx_compiled_entry_from_default(*unit, self.maker.cache_dir(), &self.maker.graph_path(probe))
                == ModelCompiledEntry::Missing {
                return Ok(Err(format!("{}: {}", unit.as_str(), NOT_COMPILED_AT_USE_REASON)));
            }
            let started = std::time::Instant::now();
            let opening = self.maker.rung_opening(probe, rung_unit(*unit));
            let opened = creation_text(self.gate.create_session("load on neural-engine", opening))?;
            Ok(opened.and_then(|opened| opened.map_err(|error| reattempt_failure(
                rung_failure_of(&self.maker, *unit, error, &self.maker.graph_path(probe)),
                || note_if_waiting(self.refusal_rule, self.note_refusal)))).and_then(|(session, list)| {
                let placement = ComputePlacement::on(PlacementUnit::NeuralEngine, list.name);
                match self.engine_checked(probe, &placement, session, started) {
                    Ok(session) => Ok((session, list)),
                    Err(refused) => {
                        note_if_waiting(self.refusal_rule, self.note_refusal);
                        Err(refused.to_string())
                    }
                }
            }))
        }, |state, _, (session, list)| {
            let placement = ComputePlacement::on(PlacementUnit::NeuralEngine, list.name);
            self.install(state, Loaded { list, placement, session })
        });
    }
}

fn reattempt_failure(failure: RungFailure<String>, note: impl FnOnce() -> bool) -> String {
    match failure {
        RungFailure::Refused(reason) => {
            note();
            reason
        }
        RungFailure::Absent(reason) | RungFailure::Failed(reason) | RungFailure::Asset(reason) => reason,
    }
}

#[cfg(test)]
#[path = "reattempt_engine_tests.rs"]
mod tests;
