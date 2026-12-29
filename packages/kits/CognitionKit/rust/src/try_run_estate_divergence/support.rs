//! Test setup for try_run_estate_divergence: the `names` builder for resolver results.

use std::collections::HashMap;

pub(super) fn names(pairs: &[(&str, &str)]) -> HashMap<String, (String, String)> {
    pairs
        .iter()
        .map(|(id, room)| (id.to_string(), ("w".to_string(), room.to_string())))
        .collect()
}
