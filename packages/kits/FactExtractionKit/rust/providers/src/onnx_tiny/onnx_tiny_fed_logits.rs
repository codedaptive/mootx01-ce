use super::feed_prompt::feed_prompt;
use super::kept_prefix::kept_prefix;
use super::onnx_tiny_cpu_engine::onnx_tiny_cpu_engine;
use fact_extraction_kit::FactExtractionError;
use std::path::Path;

pub fn onnx_tiny_fed_logits(
    package: &Path,
    prefill_tokens: usize,
    prompts: &[Vec<u32>],
) -> Result<Vec<(usize, Vec<f32>)>, FactExtractionError> {
    let mut engine = onnx_tiny_cpu_engine(package, prefill_tokens)?;
    prompts.iter().map(|prompt| {
        let kept = kept_prefix(&engine.cached, prompt);
        feed_prompt(&mut engine, prompt, None).map(|logits| (kept, logits))
    }).collect()
}
