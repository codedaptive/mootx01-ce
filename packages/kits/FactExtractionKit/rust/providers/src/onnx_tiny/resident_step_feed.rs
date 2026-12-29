pub(super) const RESIDENT_PREFILL_INPUTS: [&str; 3] = ["input_ids", "attention_mask", "position"];
pub(super) const RESIDENT_DECODE_INPUTS: [&str; 3] = ["input_ids", "attention_mask", "cache_pos"];

pub(super) fn resident_step_feed<V>(names: [&str; 3], values: [V; 3], states: Vec<(String, V)>) -> Vec<(String, V)> {
    names.into_iter().map(String::from).zip(values).chain(states).collect()
}

#[cfg(test)]
#[path = "resident_step_feed_tests.rs"]
mod tests;
