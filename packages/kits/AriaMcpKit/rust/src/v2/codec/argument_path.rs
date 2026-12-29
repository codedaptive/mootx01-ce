use super::json_path_member::json_path_member;

/// The JSONPath of a top-level argument; a caller-named key is never parsed.
pub(super) fn argument_path(key: &str) -> String {
    json_path_member(key, "$")
}
