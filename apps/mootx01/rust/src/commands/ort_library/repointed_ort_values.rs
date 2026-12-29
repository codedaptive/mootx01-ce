use std::path::Path;

use serde_json::{Map, Value};

use crate::core::runs_inside::runs_inside;

pub fn repointed_ort_values(root: &Value, dir: &Path) -> Vec<Vec<String>> {
    let Some(recall) = root.get("recall_compression").and_then(Value::as_object) else {
        return Vec::new();
    };
    let top = names_library_inside(recall, dir).then(|| vec!["recall_compression".to_owned(), "ort_library".to_owned()]);
    let profiles = recall.get("profiles").and_then(Value::as_object).into_iter().flatten()
        .filter(|(_, profile)| profile.as_object().is_some_and(|profile| names_library_inside(profile, dir)))
        .map(|(name, _)| ["recall_compression", "profiles", name.as_str(), "ort_library"].map(str::to_owned).to_vec());
    top.into_iter().chain(profiles).collect()
}

fn names_library_inside(block: &Map<String, Value>, dir: &Path) -> bool {
    block.get("ort_library").and_then(Value::as_str).is_some_and(|text| runs_inside(text, dir))
}

#[cfg(test)]
#[path = "repointed_ort_values_tests.rs"]
mod tests;
