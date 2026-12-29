// codechi:test zit
// Wiring tests that prove the `config_dir` seam routes through
// `moot_product_identity::settings::load` (two tests: key-set and key-absent).
// Callers that pass `None` for `config_dir` read the real config; these tests
// inject a scratch directory so no real config.json is read.

use aria_mcp::stats_store_path;

use crate::scratch;
use scratch::ScratchDir;

/// Wiring test (key set): stats_store_path with a scratch config dir that has
/// `daemon.stats_store` set returns that configured path. Deleting the
/// `moot_product_identity::settings::load` call in stats_store_path makes
/// this test red.
#[test]
fn wiring_key_set_returns_configured_path() {
    let scratch = ScratchDir::new("aria-ssp-wiring-set");
    let custom = scratch.join("custom-stats.sqlite");
    let json = format!(r#"{{"daemon":{{"stats_store":"{}"}}}}"#, custom.display());
    std::fs::write(scratch.join("config.json"), json).unwrap();

    let result = stats_store_path(true, Some(scratch.path()));
    assert_eq!(
        result.as_deref(),
        Some(custom.to_string_lossy().as_ref()),
        "stats_store_path must return daemon.stats_store from config.json; got {:?}",
        result
    );
}

/// Wiring test (key absent): stats_store_path with a scratch config dir that
/// has no config.json falls back to the computed default under that dir.
#[test]
fn wiring_key_absent_returns_computed_default() {
    let scratch = ScratchDir::new("aria-ssp-wiring-absent");
    // No config.json written — key is absent.
    let result = stats_store_path(true, Some(scratch.path()));
    let expected = scratch.join("moot-mgr").join("stats.sqlite");
    assert_eq!(
        result.as_deref(),
        Some(expected.to_string_lossy().as_ref()),
        "stats_store_path must fall back to <configDir>/moot-mgr/stats.sqlite; got {:?}",
        result
    );
}

/// Control: use_default=false always returns None regardless of config dir.
#[test]
fn use_default_false_returns_none() {
    let scratch = ScratchDir::new("aria-ssp-none");
    let result = stats_store_path(false, Some(scratch.path()));
    assert!(result.is_none(), "stdio mode must return None; got {:?}", result);
}
