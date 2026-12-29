use std::path::Path;

/// Step 1. Seed `<config_dir>/config.json` with the computed default
/// stats-store path when the key is absent (R6). Takes the
/// directory so a test can redirect it. Non-fatal: both the daemon and
/// moot-mgr fall back to the computed default when the setting is absent.
pub fn seed_settings_defaults(config_dir: &Path) {
    // The canonical path helper spells the subdirectory and file name once.
    let default_path = moot_product_identity::paths::daemon_stats_store_default(config_dir);
    if let Err(e) = moot_product_identity::settings::seed_defaults_if_absent(config_dir, &default_path) {
        eprintln!("mootx01: warning: could not seed config.json: {e}");
    }
}
