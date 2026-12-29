//! `expand_tilde`: expand a leading `~` in an install-map path.

use std::path::{Path, PathBuf};

/// Expand a leading `~` in an install-map path against `home`.
pub fn expand_tilde(path: &str, home: &Path) -> PathBuf {
    if path == "~" {
        return home.to_path_buf();
    }
    if let Some(rest) = path.strip_prefix("~/") {
        let mut p = home.to_path_buf();
        for seg in rest.split('/') {
            if !seg.is_empty() {
                p = p.join(seg);
            }
        }
        return p;
    }
    PathBuf::from(path)
}

#[cfg(test)]
#[path = "expand_tilde_tests.rs"]
mod tests;
