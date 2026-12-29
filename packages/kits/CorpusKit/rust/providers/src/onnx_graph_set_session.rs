//! `OnnxGraphSet::session`.

use std::sync::{Arc, Mutex};
use std::time::Instant;

use corpus_kit::encoder::EncoderError;
use model_runtime_kit::process_policy::note_if_waiting;
use model_runtime_kit::RungFailure;
use model_runtime_kit_providers::rung_unit;
use onnx_runtime_lib::{ListRefusal, ListRefusalClass, RungError};
use ort::session::Session;

use crate::model_compute_unit_of::model_compute_unit_of;
use crate::wait_for_move::wait_for_move;
use crate::shape_ladder::InferenceShape;
use super::rung_failure_of::rung_failure_of;
use super::{creation_text, OnnxGraphSet};

impl OnnxGraphSet {
    pub(super) fn session(&self, shape: InferenceShape) -> Result<Arc<Mutex<Session>>, EncoderError> {
        let step = format!("entrypoint '{}' lookup", shape.entrypoint_name());
        loop {
            let (list, placement, generation) = {
                let mut state = self.lock();
                if state.fall_back.moving() {
                    let woken = state.fall_back.watch();
                    drop(state);
                    wait_for_move(woken);
                    continue;
                }
                if let Some(session) = state.sessions.get(&shape) { return Ok(Arc::clone(session)); }
                if self.gpu_barred(&state.placement) {
                    return Err(EncoderError::EngineRefused(model_runtime_kit::process_policy::GPU_LOAD_BARRED.into()));
                }
                let list = state.list.clone().ok_or_else(|| EncoderError::LoadFailed(
                    format!("{}: no provider list is installed for a later shape", self.gate.model())))?;
                (list, state.placement.clone(), state.generation)
            };
            let started = Instant::now();
            let session = creation_text(self.gate.create_session(&step, self.maker.creation(shape, &list)))?.map_err(|error| {
                let unit = model_compute_unit_of(placement.unit);
                let failed = RungError::Failed { unit: rung_unit(unit),
                    refusals: vec![ListRefusal { list: list.name, class: ListRefusalClass::Other, error: error.clone() }] };
                match rung_failure_of(&self.maker, unit, failed, &self.maker.graph_path(shape)) {
                    RungFailure::Refused(reason) if note_if_waiting(self.refusal_rule, self.note_refusal) => EncoderError::EngineRefused(reason),
                    _ => EncoderError::LoadFailed(error),
                }
            })?;
            let session = match self.engine_checked(shape, &placement, session, started) {
                Ok(session) => session,
                Err(EncoderError::EngineRefused(reason)) => {
                    self.fall_back(reason, generation)?;
                    continue;
                }
                Err(other) => return Err(other),
            };
            let mut state = self.lock();
            if state.generation != generation { continue; }
            return Ok(Arc::clone(state.sessions.entry(shape).or_insert_with(|| Arc::new(Mutex::new(session)))));
        }
    }
}

#[cfg(test)]
#[path = "onnx_graph_set_session_tests.rs"]
mod tests;
