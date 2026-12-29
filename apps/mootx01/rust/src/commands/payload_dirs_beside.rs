//! commands/payload_dirs_beside.rs — where the required-model step looks for a
//! release payload's model packages beside the running binary.

use std::path::{Path, PathBuf};

/// The models directories a release payload beside `binary` may hold: the
/// extracted archive's layout (`<dir>/share/mootx01/models`) and the installed
/// layout (`moot_product_identity::installed_share::models_dir`). Symlinks in
/// the binary path are resolved first, so a binary launched through a PATH
/// link (`std::env::current_exe` on macOS can return the invoked link) finds
/// the payload beside the real binary; a path that does not resolve is used
/// as given.
pub fn payload_dirs_beside(binary: &Path) -> Vec<PathBuf> {
    let binary = std::fs::canonicalize(binary).unwrap_or_else(|_| binary.to_path_buf());
    let dir = binary.parent().unwrap_or(Path::new("."));
    vec![dir.join("share").join("mootx01").join("models"), moot_product_identity::installed_share::models_dir(&binary)]
}
