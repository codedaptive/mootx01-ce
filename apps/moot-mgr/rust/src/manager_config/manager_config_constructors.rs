use std::collections::HashMap;
use std::path::Path;

use super::{
    environment_map, ManagerConfig, DEFAULT_RETENTION_CADENCE_SECS, DEFAULT_RETENTION_WINDOW_SECS,
    RETENTION_CADENCE_ENV_KEY, RETENTION_WINDOW_ENV_KEY,
};

impl ManagerConfig {
    /// Memberwise constructor for explicit configuration (used by tests).
    pub fn new(
        store_path: impl Into<String>,
        retention_window_secs: i64,
        retention_cadence_secs: i64,
    ) -> Self {
        ManagerConfig {
            store_path: store_path.into(),
            retention_window_secs,
            retention_cadence_secs,
        }
    }

    /// Resolve configuration from the process environment, applying defaults.
    pub fn from_environment() -> Self {
        Self::from_environment_map(&environment_map(), None)
    }

    /// Resolve configuration from an injected environment map and an optional
    /// configuration directory.
    ///
    /// - `env`: the environment map (injectable for tests).
    /// - `config_dir`: the directory that contains `config.json`. Pass `None`
    ///   in production (uses the product default). Pass `Some(dir)` in tests
    ///   to inject a scratch directory without touching the real config file.
    pub fn from_environment_map(
        env: &HashMap<String, String>,
        config_dir: Option<&Path>,
    ) -> Self {
        let store_path = resolve_store_path(config_dir);
        let window = resolve_positive_secs(
            env.get(RETENTION_WINDOW_ENV_KEY),
            DEFAULT_RETENTION_WINDOW_SECS,
        );
        let cadence = resolve_positive_secs(
            env.get(RETENTION_CADENCE_ENV_KEY),
            DEFAULT_RETENTION_CADENCE_SECS,
        );
        ManagerConfig {
            store_path,
            retention_window_secs: window,
            retention_cadence_secs: cadence,
        }
    }
}

/// Resolve the store path: `config.json` setting, else the computed default.
///
/// Precedence (highest to lowest):
///   1. `daemon.stats_store` key in `<config-dir>/config.json` (R6 (docs/reference/MOOT_MGR_SPEC.md)): a
///      changeable setting that `mootx01 install` seeds and operators can edit.
///   2. `<configuration>/moot-mgr/stats.sqlite` — the same file the resident
///      daemon's `stats_store_path` resolves when the setting is absent.
///
/// The `config_dir` parameter is the directory containing `config.json`.
/// Pass `None` in production. Pass `Some(dir)` in tests to inject a scratch
/// directory without touching the developer's real configuration file.
fn resolve_store_path(config_dir: Option<&Path>) -> String {
    // No env tier: the setting is the variable (ruling W-6 (docs/reference/MOOT_MGR_SPEC.md)).
    let owned;
    let dir: &Path = match config_dir {
        Some(p) => p,
        None => {
            owned = moot_product_identity::storage::configuration_directory();
            &owned
        }
    };
    // R6 (docs/reference/MOOT_MGR_SPEC.md): check config.json for an operator-defined path before the default.
    // Reading through the injected directory makes this testable without
    // touching the developer's real configuration file.
    if let Some(p) = moot_product_identity::settings::load(dir).daemon_stats_store {
        return p;
    }
    // Default: <configuration>/moot-mgr/stats.sqlite, the same path the
    // resident daemon's stats_store_path resolves when the setting is absent,
    // so both processes open the same store out of the box.
    moot_product_identity::paths::daemon_stats_store_default(dir)
}

/// Parse a positive whole-second interval, falling back to `default` on absent /
/// non-numeric / non-positive input.
fn resolve_positive_secs(raw: Option<&String>, default: i64) -> i64 {
    match raw.and_then(|s| s.parse::<i64>().ok()) {
        Some(secs) if secs > 0 => secs,
        _ => default,
    }
}
