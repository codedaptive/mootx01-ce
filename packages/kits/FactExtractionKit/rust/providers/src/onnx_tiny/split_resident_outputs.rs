use std::collections::HashMap;

pub(super) fn split_resident_outputs<V>(
    outputs: Vec<(String, V)>, state_names: &[String],
) -> (Option<V>, Vec<(String, V)>) {
    let mut outputs: HashMap<_, _> = outputs.into_iter().collect();
    let logits = outputs.remove("logits");
    let states = state_names.iter().filter_map(|name| outputs.remove_entry(name)).collect();
    (logits, states)
}

#[cfg(test)]
#[path = "split_resident_outputs_tests.rs"]
mod tests;
