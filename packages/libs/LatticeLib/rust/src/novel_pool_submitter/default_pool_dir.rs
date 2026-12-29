// novel_pool_submitter/default_pool_dir.rs — default_pool_dir, the pool directory from the environment or the platform rule.

#[cfg(target_os = "macos")]
use super::apple_pool_directory;
#[cfg(not(target_os = "macos"))]
use super::configured_pool_directory;
use std::env;
use std::path::PathBuf;

/// Resolves the pool directory from environment or the product default:
///   1. `LATTICE_POOL_DIR` env var, if set and non-empty.
///   2. macOS: `<home>/Library/Application Support/com.mootx01.lattice/pool`,
///      the same directory the other port resolves. A Mac runs both ports, so both must
///      reduce into one writable `WordClassTable.json`; the pool is a
///      machine-wide resource there, beside the install's folder rather than
///      inside it.
///   3. Linux and Windows: `<configuration>/lattice/pool`, where the
///      configuration directory is the product identity's
///      (`${XDG_DATA_HOME:-~/.local/share}/mootx01`, or
///      `%LOCALAPPDATA%\com.mootx01.ce`). No other port targets either
///      platform, so the pool belongs in the one folder the install owns.
///
/// A relative result is the NO-TRUSTED-LOCATION sentinel: the home lookup
/// failed. Both consumers fail closed on it (`default_submitter` returns the
/// no-op submitter, `word_class_table::load_writable_table` falls back to the
/// bundled table). Never write to, or load from, a relative result.
pub fn default_pool_dir() -> PathBuf {
    // Priority 1: explicit env var.
    if let Ok(dir) = env::var("LATTICE_POOL_DIR") {
        if !dir.is_empty() {
            return PathBuf::from(dir);
        }
    }
    #[cfg(target_os = "macos")]
    {
        apple_pool_directory(
            &moot_product_identity::storage::process_home()
                .join("Library")
                .join("Application Support"),
        )
    }
    #[cfg(not(target_os = "macos"))]
    {
        configured_pool_directory(&moot_product_identity::storage::configuration_directory())
    }
}
