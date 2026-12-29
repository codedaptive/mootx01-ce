//! Where moot-mgr reads its control token.

use std::path::PathBuf;

/// The moot-mgr control token file: `<configuration>/moot-mgr/control.token`,
/// beside the manager's store, where moot-mgr reads its default token.
#[cfg(target_os = "windows")]
pub fn mgr_control_token_file() -> PathBuf {
    genius_locus_kit::EstateCatalog::configuration_directory()
        .join("moot-mgr")
        .join("control.token")
}
