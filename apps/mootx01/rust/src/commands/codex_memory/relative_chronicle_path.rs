use super::*;

/// Derive `file`'s path relative to `root`, using `/` as the separator
/// regardless of host OS so the stored location string (and the dedup
/// index's keys) are stable across platforms no matter which OS filed the
/// import.
///
/// Uses `Path::strip_prefix`, which compares path COMPONENTS rather than
/// raw strings, so no manual separator handling is needed. Returns `None`
/// when `file` is not (or can no longer be determined to be, e.g. after a
/// TOCTOU move) inside `root`.
pub(super) fn relative_chronicle_path(root: &Path, file: &Path) -> Option<String> {
    let relative = file.strip_prefix(root).ok()?;
    let joined = relative
        .components()
        .map(|c| c.as_os_str().to_string_lossy().into_owned())
        .collect::<Vec<_>>()
        .join("/");
    if joined.is_empty() { None } else { Some(joined) }
}
