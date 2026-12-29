//! `parent_folder`: the parent folder of a vault-relative key.

/// Return the parent folder portion of a vault-relative key (empty = root).
pub(crate) fn parent_folder(key: &str) -> String {
    match key.rfind('/') {
        Some(idx) => key[..idx].to_owned(),
        None => String::new(),
    }
}
