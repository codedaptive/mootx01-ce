use super::decoder_exit::DecoderExit;
use super::feed_prompt::feed_prompt;
use super::first_json_object::first_json_object;
use super::greedy_token::greedy_token;
use super::native_generation_failure::native_generation_failure;
use super::tiny_steps::TinySteps;
use super::onnx_tiny_engine_steps::check_deadline;
use super::prompt_bounds::PromptBounds;
use super::prompt_refusal::prompt_refusal;
use fact_extraction_kit::FactExtractionError;

pub(super) fn generate_tiny(
    steps: &mut dyn TinySteps, prompt: &str, maximum_input_tokens: Option<usize>, deadline: Option<i64>,
) -> Result<String, FactExtractionError> {
    let ids = steps.tokenizer().encode(prompt, false)
        .map_err(|error| format!("encode NuExtract prompt: {error}"))?
        .get_ids().to_vec();
    check_prompt(steps, ids.len(), maximum_input_tokens)?;
    let mut logits = feed_prompt(steps, &ids, deadline)?;
    let mut generated = Vec::new();
    let mut exit = DecoderExit::MaximumNewTokens;
    let mut stopped_on = None;
    for _ in 0..steps.maximum_new_tokens() {
        let next = greedy_token(&logits)
            .ok_or_else(|| FactExtractionError::InferenceFailed("NuExtract returned no logits".into()))?;
        if steps.stop_tokens().contains(&next) {
            stopped_on = Some(next);
            exit = DecoderExit::StopToken(next);
            break;
        }
        if steps.cached().len() >= steps.capacity() {
            exit = DecoderExit::CacheCapacity;
            break;
        }
        generated.push(next);
        let decoded = decode_output(steps, &generated)?;
        if let Some(object) = first_json_object(&decoded) {
            return Ok(object.to_string());
        }
        check_deadline(deadline)?;
        logits = steps.step(next, steps.cached().len())?;
    }
    let decoded = decode_output(steps, &generated)?;
    native_generation_failure("output ended without a complete JSON object", ids.len(), generated.len(), stopped_on,
        &decoded);
    Err(FactExtractionError::NeedsSubdivision(exit.refusal(generated.len(), decoded.chars().count())))
}

fn check_prompt(steps: &dyn TinySteps, length: usize, maximum_input_tokens: Option<usize>) -> Result<(), FactExtractionError> {
    let refusal = prompt_refusal(length, &PromptBounds {
        maximum_input_tokens,
        maximum_tokens: steps.capacity(),
        maximum_new_tokens: steps.maximum_new_tokens(),
        prefill_tokens: steps.prefill_tokens(),
    });
    match refusal {
        Some(reason) => {
            native_generation_failure(reason, length, 0, None, "");
            Err(FactExtractionError::NeedsSubdivision(reason.into()))
        }
        None => Ok(()),
    }
}

fn decode_output(steps: &dyn TinySteps, generated: &[u32]) -> Result<String, FactExtractionError> {
    steps.tokenizer().decode(generated, true)
        .map_err(|error| FactExtractionError::InferenceFailed(format!("decode NuExtract output: {error}")))
}

#[cfg(test)]
#[path = "generate_tiny_tests.rs"]
mod tests;
