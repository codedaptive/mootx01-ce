// The legacy Windows base directory on this host, if it ever had one.

use std::path::PathBuf;

#[cfg(target_os = "windows")]
use super::legacy_windows_base_directory_from;

/// The old base directory on this host, or `None` when this host never had
/// one. Only Windows did: Linux resolved `UNIX_DATA_FOLDER` before the catalog
/// and after it, and macOS is a developer-run target for this port.
pub fn legacy_windows_base_directory() -> Option<PathBuf> {
    #[cfg(target_os = "windows")]
    {
        Some(legacy_windows_base_directory_from(
            moot_product_identity::storage::process_home(),
            |name| std::env::var(name).ok().filter(|value| !value.is_empty()),
        ))
    }
    #[cfg(not(target_os = "windows"))]
    {
        None
    }
}
