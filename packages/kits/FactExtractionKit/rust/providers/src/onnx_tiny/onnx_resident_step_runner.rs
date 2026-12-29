use super::resident_step_failure::resident_step_failure;
use super::resident_step_feed::{resident_step_feed, RESIDENT_DECODE_INPUTS, RESIDENT_PREFILL_INPUTS};
use super::split_resident_outputs::split_resident_outputs;
use super::ResidentStepRunner;
use crate::onnx_graph::onnx_logits;
use fact_extraction_kit::FactExtractionError;
use model_runtime_kit::{LoraAdapterBoundRequest, ResidentAdapterChoice};
use model_runtime_kit_providers::ResidentBase;
use ort::value::{DynValue, Tensor};
use std::sync::Arc;

type Values = Vec<(String, DynValue)>;

pub struct OnnxResidentStepRunner<B: ResidentBase<StepInputs = Values, StepOutputs = Values>> {
    base: Arc<B>,
    states: Values,
}

impl<B: ResidentBase<StepInputs = Values, StepOutputs = Values>> OnnxResidentStepRunner<B> {
    pub fn new(base: Arc<B>) -> Self { Self { base, states: Vec::new() } }

    fn accept(&mut self, outputs: Values) -> Result<Vec<f32>, FactExtractionError> {
        let (output, states) = split_resident_outputs(outputs, self.base.step_layout().names());
        let output = output
            .ok_or_else(|| FactExtractionError::InferenceFailed("NuExtract resident step returned no logits".into()))?;
        let logits = onnx_logits(&output).map_err(|error| resident_step_failure(error.into()))?;
        self.states = states;
        Ok(logits)
    }
}

impl<B: ResidentBase<StepInputs = Values, StepOutputs = Values>> ResidentStepRunner for OnnxResidentStepRunner<B> {
    fn kv_max(&self) -> usize { self.base.step_layout().kv_max() }
    fn prefill_tokens(&self) -> usize { self.base.load_record().prefill_input_length }

    fn prefill(
        &mut self, request: &LoraAdapterBoundRequest, adapter: ResidentAdapterChoice,
        ids: &[i32], mask: &[i32], position: i32,
    ) -> Result<Vec<f32>, FactExtractionError> {
        self.states.clear();
        let states = self.base.fresh_states().map_err(resident_step_failure)?;
        let inputs = resident_step_feed(RESIDENT_PREFILL_INPUTS, [
            tensor([1, ids.len()], ids.to_vec())?,
            tensor([1, mask.len()], mask.to_vec())?,
            tensor([1], vec![position])?,
        ], states);
        let outputs = self.base.prefill(request, adapter, inputs).map_err(resident_step_failure)?;
        self.accept(outputs)
    }

    fn decode(
        &mut self, request: &LoraAdapterBoundRequest, adapter: ResidentAdapterChoice,
        token: i32, mask: &[i32], cache_pos: i32,
    ) -> Result<Vec<f32>, FactExtractionError> {
        let inputs = resident_step_feed(RESIDENT_DECODE_INPUTS, [
            tensor([1, 1], vec![token])?,
            tensor([1, mask.len()], mask.to_vec())?,
            tensor([1], vec![cache_pos])?,
        ], std::mem::take(&mut self.states));
        let outputs = self.base.decode(request, adapter, inputs).map_err(resident_step_failure)?;
        self.accept(outputs)
    }
}

fn tensor<const N: usize>(shape: [usize; N], values: Vec<i32>) -> Result<DynValue, FactExtractionError> {
    Tensor::from_array((shape, values))
        .map(Tensor::into_dyn)
        .map_err(|error| FactExtractionError::InferenceFailed(error.to_string()))
}
