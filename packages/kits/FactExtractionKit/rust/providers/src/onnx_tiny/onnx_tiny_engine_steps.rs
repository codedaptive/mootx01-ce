use super::decode_mask::decode_mask;
use super::decode_step_ids::decode_step_ids;
use super::onnx_tiny_engine::OnnxTinyEngine;
use super::prefill_inputs::prefill_inputs;
use crate::onnx_graph::onnx_logits;
use fact_extraction_kit::FactExtractionError;
use ort::session::{Session, SessionInputValue};
use ort::value::{DynValue, Tensor};
use std::time::{SystemTime, UNIX_EPOCH};

type Inputs = Vec<(&'static str, SessionInputValue<'static>)>;

impl OnnxTinyEngine {
    pub(super) fn prefill(&mut self, prompt: &[u32]) -> Result<Vec<f32>, FactExtractionError> {
        let length = self.geometry.prefill_tokens;
        let inputs = prefill_inputs(prompt, length)
            .ok_or_else(|| FactExtractionError::NeedsSubdivision("prompt exceeds the fixed prefill shape".into()))?;
        self.cached.clear();
        let logits = run(&mut self.prefill, &mut self.cache, vec![
            ("input_ids", tensor([1, length], inputs.ids)?),
            ("attention_mask", tensor([1, length], inputs.mask)?),
            ("position", tensor([1], vec![inputs.position])?),
        ], "prefill_b")?;
        self.cached.extend_from_slice(prompt);
        Ok(logits)
    }

    pub(super) fn step(&mut self, token: u32, position: usize) -> Result<Vec<f32>, FactExtractionError> {
        let maximum = self.geometry.maximum_tokens;
        let (id, slot) = decode_step_ids(token, position)?;
        self.cached.truncate(position);
        let logits = run(&mut self.decode, &mut self.cache, vec![
            ("input_ids", tensor([1, 1], vec![id])?),
            ("attention_mask", tensor([1, maximum], decode_mask(position, maximum))?),
            ("cache_pos", tensor([1], vec![slot])?),
        ], "decode_b")?;
        self.cached.push(token);
        Ok(logits)
    }
}

pub(super) fn check_deadline(deadline: Option<i64>) -> Result<(), FactExtractionError> {
    let now = SystemTime::now().duration_since(UNIX_EPOCH).ok()
        .and_then(|duration| i64::try_from(duration.as_millis()).ok()).unwrap_or(i64::MAX);
    match deadline {
        Some(deadline) if now >= deadline => Err(FactExtractionError::TimedOut("shaped generation deadline elapsed".into())),
        _ => Ok(()),
    }
}

fn tensor<const N: usize>(shape: [usize; N], values: Vec<i32>) -> Result<SessionInputValue<'static>, FactExtractionError> {
    Tensor::from_array((shape, values)).map(SessionInputValue::from)
        .map_err(|error| FactExtractionError::InferenceFailed(format!("build NuExtract input tensor: {error}")))
}

fn run(session: &mut Session, cache: &mut [DynValue; 2], inputs: Inputs, graph: &str) -> Result<Vec<f32>, FactExtractionError> {
    let failed = |stage: &str| FactExtractionError::InferenceFailed(format!("run NuExtract {graph}: {stage}"));
    let [key, value] = &*cache;
    let mut fed: Vec<(&str, SessionInputValue<'_>)> = inputs;
    fed.push(("cache_k", key.into()));
    fed.push(("cache_v", value.into()));
    let mut outputs = session.run(fed).map_err(|error| failed(&error.to_string()))?;
    let logits = onnx_logits(outputs.get("logits").ok_or_else(|| failed("no logits"))?).map_err(|_| failed("logits"))?;
    let present = [outputs.remove("present_cache_k"), outputs.remove("present_cache_v")];
    let [Some(key), Some(value)] = present else { return Err(failed("no present cache")) };
    *cache = [key, value];
    Ok(logits)
}
