//! Shared setup for the ObsidianAdapter disk tests: temp vaults and note files.

use crate::common::TempPath;

/// A fresh, empty vault directory under the OS temp dir. The name carries a
/// uuid, so concurrent tests never share a vault. The caller holds the guard
/// for the whole test; dropping it removes the vault, panic or not.
pub(super) fn temp_vault() -> TempPath {
    TempPath::dir("vaultkit-obsidian")
}

pub(super) fn write_note(vault: &std::path::Path, rel: &str, content: &str) {
    let path = vault.join(rel);
    if let Some(p) = path.parent() {
        std::fs::create_dir_all(p).unwrap();
    }
    std::fs::write(path, content).unwrap();
}
