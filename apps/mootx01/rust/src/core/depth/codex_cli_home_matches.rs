//! `codex_cli_home_matches`: whether `home` is the real user's home, so the live Codex registry may change.

use std::path::{Path, PathBuf};

/// Production guard: a fixture/alternate home must never mutate the live Codex
/// registry. The CLI resolves CODEX_HOME itself for the actual user's install.
pub fn codex_cli_home_matches(home: &Path) -> bool {
    std::env::var_os("HOME").or_else(|| std::env::var_os("USERPROFILE"))
        .map(PathBuf::from).as_deref() == Some(home)
}
