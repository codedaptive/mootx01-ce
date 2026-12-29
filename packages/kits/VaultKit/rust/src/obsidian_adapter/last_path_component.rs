//! `last_path_component`: the last component of a vault-relative key.

/// Return the last path component of a vault-relative key; nothing is stripped (the key carries no extension).
pub(crate) fn last_path_component(key: &str) -> String {
    key.split('/').next_back().unwrap_or(key).to_owned()
}
