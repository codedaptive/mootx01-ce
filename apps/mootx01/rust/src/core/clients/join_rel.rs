//! `join_rel`: join a `/`-delimited relative path with the OS-native separator.

use std::path::{Path, PathBuf};

/// Join a `/`-delimited relative path onto `base` one component at a time so
/// PathBuf uses the OS-native separator on every platform.
///
/// On Windows, `base.join(".codex/config.toml")` produces the mixed result
/// `C:\Users\Bob/.codex/config.toml` because PathBuf keeps the `/` from the
/// embedded literal. Splitting on `/` and calling `.join()` per segment lets
/// PathBuf insert `\` on Windows and `/` on POSIX — consistent native output.
pub(crate) fn join_rel(base: &Path, rel: &str) -> PathBuf {
    let mut p = base.to_path_buf();
    for seg in rel.split('/') {
        if !seg.is_empty() {
            p = p.join(seg);
        }
    }
    p
}

#[cfg(test)]
#[path = "join_rel_tests.rs"]
mod tests;
