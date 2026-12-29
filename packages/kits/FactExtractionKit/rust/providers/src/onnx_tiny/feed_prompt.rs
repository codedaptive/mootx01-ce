use super::kept_prefix::kept_prefix;
use super::onnx_tiny_engine_steps::check_deadline;
use super::tiny_steps::TinySteps;
use fact_extraction_kit::FactExtractionError;

pub(super) fn feed_prompt(steps: &mut dyn TinySteps, prompt: &[u32], deadline: Option<i64>) -> Result<Vec<f32>, FactExtractionError> {
    let kept = kept_prefix(steps.cached(), prompt);
    if kept == 0 {
        check_deadline(deadline)?;
        return steps.prefill(prompt);
    }
    let mut logits = Vec::new();
    for (position, &token) in prompt.iter().enumerate().skip(kept) {
        check_deadline(deadline)?;
        logits = steps.step(token, position)?;
    }
    Ok(logits)
}
