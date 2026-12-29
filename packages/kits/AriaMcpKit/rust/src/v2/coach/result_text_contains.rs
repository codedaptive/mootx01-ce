use serde_json::Value;

/// Returns true when content[0].text contains the given substring.
pub(super) fn result_text_contains(result: &Value, substring: &str) -> bool {
    result
        .get("content")
        .and_then(|c| c.as_array())
        .and_then(|a| a.first())
        .and_then(|e| e.get("text"))
        .and_then(|t| t.as_str())
        .map(|text| text.contains(substring))
        .unwrap_or(false)
}
