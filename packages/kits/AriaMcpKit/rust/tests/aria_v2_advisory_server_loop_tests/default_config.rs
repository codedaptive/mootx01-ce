use aria_mcp::server::ServerConfig;

use super::support::{call_via_loop, data};

// ---------------------------------------------------------------------------
// Negative cases — default config produces no advisory fields
// ---------------------------------------------------------------------------

/// Negative: `version_skew` key is absent from `moot_estate_ping` data when
/// `ServerConfig.version_skew` is the default empty string.
#[test]
fn no_version_skew_omits_key_from_ping_via_server_loop() {
    // default_inmemory() sets version_skew: String::new()
    let cfg = ServerConfig::default_inmemory();
    let resp = call_via_loop(cfg, "moot_estate_ping");
    let d = data(&resp);

    assert!(
        d.as_object().expect("data must be an object").get("version_skew").is_none(),
        "moot_estate_ping must NOT carry version_skew when ServerConfig.version_skew is empty; \
         got: {:?}",
        d["version_skew"]
    );
}

/// Negative: `update_available` key is absent from `moot_estate_ping` data
/// when `ServerConfig.update_advisory` is None.
#[test]
fn no_update_advisory_omits_key_from_ping_via_server_loop() {
    // default_inmemory() sets update_advisory: None
    let cfg = ServerConfig::default_inmemory();
    let resp = call_via_loop(cfg, "moot_estate_ping");
    let d = data(&resp);

    assert!(
        d.as_object().expect("data must be an object").get("update_available").is_none(),
        "moot_estate_ping must NOT carry update_available when ServerConfig.update_advisory is None; \
         got: {:?}",
        d["update_available"]
    );
}

/// Negative: `version_skew` key is absent from `moot_estate_status` data when
/// `ServerConfig.version_skew` is the default empty string.
#[test]
fn no_version_skew_omits_key_from_status_via_server_loop() {
    // default_inmemory() sets version_skew: String::new()
    let cfg = ServerConfig::default_inmemory();
    let resp = call_via_loop(cfg, "moot_estate_status");
    let d = data(&resp);

    assert!(
        d.as_object().expect("data must be an object").get("version_skew").is_none(),
        "moot_estate_status must NOT carry version_skew when ServerConfig.version_skew is empty; \
         got: {:?}",
        d["version_skew"]
    );
}

/// Negative: `update_available` key is absent from `moot_estate_status` data
/// when `ServerConfig.update_advisory` is None.
#[test]
fn no_update_advisory_omits_key_from_status_via_server_loop() {
    // default_inmemory() sets update_advisory: None
    let cfg = ServerConfig::default_inmemory();
    let resp = call_via_loop(cfg, "moot_estate_status");
    let d = data(&resp);

    assert!(
        d.as_object().expect("data must be an object").get("update_available").is_none(),
        "moot_estate_status must NOT carry update_available when ServerConfig.update_advisory is None; \
         got: {:?}",
        d["update_available"]
    );
}
