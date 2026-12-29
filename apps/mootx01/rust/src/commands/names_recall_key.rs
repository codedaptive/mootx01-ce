use serde_json::Value;

pub fn names_recall_key(root: &Value, key: &str) -> bool {
    let Some(recall) = root.get("recall_compression").and_then(Value::as_object) else { return false };
    recall.contains_key(key)
        || recall.get("profiles").and_then(Value::as_object).is_some_and(|profiles| {
            profiles.values().filter_map(Value::as_object).any(|profile| profile.contains_key(key))
        })
}

#[cfg(test)]
#[path = "ort_library/names_ort_library_tests.rs"]
mod tests;
