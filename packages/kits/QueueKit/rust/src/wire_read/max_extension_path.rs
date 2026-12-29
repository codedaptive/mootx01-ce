// MAX_EXTENSION_PATH: the longest coding path a value inside `extensions` may sit at.

/// Longest coding path a value inside `extensions` may sit at, array indices
/// counting (`extensions.k` is 2). 100 is under serde_json's own limit of 128,
/// which `read_extensions` runs inside.
pub(crate) const MAX_EXTENSION_PATH: usize = 100;
