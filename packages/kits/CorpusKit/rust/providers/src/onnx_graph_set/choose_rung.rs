use std::time::Instant;

use corpus_kit::encoder::{ComputePlacement, EncoderError, PlacementUnit};
use model_runtime_kit::RungFailure;
use model_runtime_kit_providers::onnx_compiled_entry_from_default;

use crate::placement_unit_of::placement_unit_of;

use super::ladder_walk::ladder_walk;
use super::{Loaded, OnnxGraphSet};

impl OnnxGraphSet {
    pub(super) fn choose_rung(&self, unit: PlacementUnit) -> Result<Loaded, EncoderError> {
        let probe = self.ladder.smallest();
        let graph = self.maker.graph_path(probe);
        let ((session, list), placement) = ladder_walk(self.gate.model(), unit, self.refusal_rule,
            self.refused_in_process, self.note_refusal, |rung| onnx_compiled_entry_from_default(rung, self.maker.cache_dir(), &graph),
            |rung| {
                let started = Instant::now();
                let (session, list) = match self.load_probe(rung)? {
                    Ok(opened) => opened,
                    Err(failure) => return Ok(Err(failure)),
                };
                let name = list.name;
                Ok(match self.engine_checked(probe, &ComputePlacement::on(placement_unit_of(rung), name), session, started) {
                    Ok(session) => Ok(((session, list), name)),
                    Err(EncoderError::EngineRefused(reason)) => Err(RungFailure::Refused(reason)),
                    Err(other) => Err(RungFailure::Failed(other.to_string())),
                })
            })?;
        Ok(Loaded { list, placement, session })
    }
}
