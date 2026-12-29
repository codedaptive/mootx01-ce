/// Resolve the stats-store path for telemetry wiring.
///
/// ## Enable path
///
/// Telemetry is opt-in for stdio (short-lived processes). For the resident
/// HTTP daemon (`MOOTX01_HTTP_PORT` set), the path is computed from the
/// product's configuration directory so the daemon self-reports without
/// operator configuration.
///
/// Resolution:
///
/// - `use_default` is `false` (stdio mode) → return `None` (telemetry off).
/// - `use_default` is `true` (resident HTTP mode):
///   1. `daemon.stats_store` key in `<config-dir>/config.json`: a changeable
///      value operators can edit without rebuilding.
///   2. Fallback: `<config-dir>/moot-mgr/stats.sqlite` (the same file
///      `moot-mgr`'s `resolve_store_path` targets when no override is set).
///
/// Note: this function runs on Linux and Windows, not on macOS. The absolute
/// path differs per platform:
///   - Linux:   `${XDG_DATA_HOME:-~/.local/share}/mootx01/…`
///   - Windows: `%LOCALAPPDATA%\com.mootx01.ce\…`
///
/// The `config_dir` parameter is the directory that contains `config.json`.
/// Pass `None` in production (uses the product default). Pass `Some(dir)` in
/// tests to inject a scratch directory without touching the real config file.
pub fn stats_store_path(use_default: bool, config_dir: Option<&std::path::Path>) -> Option<String> {
    if !use_default {
        // stdio mode: telemetry off by default.
        return None;
    }
    let owned;
    let dir: &std::path::Path = match config_dir {
        Some(p) => p,
        None => {
            owned = moot_product_identity::storage::configuration_directory();
            &owned
        }
    };
    // Step 1: check `config.json` in the configuration directory for an
    // operator-set path. Reading through the injected directory makes this
    // testable without touching the real config file.
    if let Some(p) = moot_product_identity::settings::load(dir).daemon_stats_store {
        return Some(p);
    }
    // Step 2: computed default — the same file `resolve_store_path` targets
    // in manager_config.rs when no setting is set, so both processes open the
    // same store out of the box.
    Some(moot_product_identity::paths::daemon_stats_store_default(
        dir,
    ))
}
