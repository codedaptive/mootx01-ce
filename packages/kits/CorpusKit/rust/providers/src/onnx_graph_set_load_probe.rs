//! `OnnxGraphSet::load_probe`.

use corpus_kit::encoder::EncoderError;
use model_runtime_kit::{ModelComputeUnit, RungFailure};
use model_runtime_kit_providers::rung_unit;
use onnx_runtime_lib::ProviderList;
use ort::session::Session;

use super::rung_failure_of::rung_failure_of;
use super::{creation_text, OnnxGraphSet};

impl OnnxGraphSet {
    pub(super) fn load_probe(&self, unit: ModelComputeUnit)
        -> Result<Result<(Session, ProviderList), RungFailure<String>>, EncoderError> {
        let probe = self.ladder.smallest();
        let opening = self.maker.rung_opening(probe, rung_unit(unit));
        let opened = creation_text(self.gate.create_session(&format!("load on {}", unit.as_str()), opening))?;
        Ok(opened.map_err(RungFailure::Failed)
            .and_then(|opened| opened.map_err(|error| rung_failure_of(&self.maker, unit, error, &self.maker.graph_path(probe)))))
    }
}
