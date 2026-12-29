use super::*;

/// Inject the estate `memory_id` into a restored file's YAML front matter.
///
/// Thin wrapper over `front_matter_inject_field` for the key
/// `moot_memory_id`. `front_matter_strip` is the exact byte inverse.
pub fn front_matter_inject(content: &str, memory_id: &str) -> String {
    front_matter_inject_field(content, FRONT_MATTER_ID_KEY, memory_id)
}
