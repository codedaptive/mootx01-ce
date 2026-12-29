use super::*;

/// Strip the estate `memory_id` that `front_matter_inject` placed in a file.
///
/// Thin wrapper over `front_matter_strip_field` for the key `moot_memory_id`.
/// Returns `(Some(id), body)` with `body` byte-identical to the content that
/// was injected, or `(None, content unchanged)` when no id line is present.
pub fn front_matter_strip(content: &str) -> (Option<String>, String) {
    front_matter_strip_field(content, FRONT_MATTER_ID_KEY)
}
