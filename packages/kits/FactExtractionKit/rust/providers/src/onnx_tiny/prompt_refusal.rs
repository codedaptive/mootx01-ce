use super::prompt_bounds::PromptBounds;

pub(super) fn prompt_refusal(length: usize, bounds: &PromptBounds) -> Option<&'static str> {
    let maximum_prompt = bounds.maximum_tokens.saturating_sub(bounds.maximum_new_tokens.saturating_add(1));
    if bounds.maximum_input_tokens.is_some_and(|maximum| length > maximum) {
        Some("prompt exceeds shaped input-token budget")
    } else if length == 0 || length > maximum_prompt {
        Some("prompt exceeds token context including output reserve")
    } else if length > bounds.prefill_tokens {
        Some("prompt exceeds the fixed prefill shape")
    } else {
        None
    }
}

#[cfg(test)]
#[path = "prompt_refusal_tests.rs"]
mod tests;
