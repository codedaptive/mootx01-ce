// paths.rs — the daemon stats-store path under a configuration directory.

use std::path::Path;

/// The canonical stats-store path for the moot-mgr / daemon pair:
/// `<config_dir>/moot-mgr/stats.sqlite`.
///
/// The install seeder, moot-mgr's config resolver and AriaMcpKit's runtime
/// call this function, so the subdirectory and filename are spelled once per port.
pub fn daemon_stats_store_default(config_dir: &Path) -> String {
    config_dir
        .join("moot-mgr")
        .join("stats.sqlite")
        .to_string_lossy()
        .into_owned()
}
