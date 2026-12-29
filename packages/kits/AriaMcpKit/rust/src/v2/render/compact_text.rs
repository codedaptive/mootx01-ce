use super::V2_COMPACT_TEXT_SCALAR_LIMIT;

/// Clamp user-facing compact text by Unicode scalar values, never bytes.
pub fn compact_text(value: &str) -> String {
    value.chars().take(V2_COMPACT_TEXT_SCALAR_LIMIT).collect()
}
