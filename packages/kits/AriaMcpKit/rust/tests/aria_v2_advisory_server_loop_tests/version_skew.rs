use aria_mcp::server::ServerConfig;

use super::support::{call_via_loop, data, SKEW_ADVISORY};

// ---------------------------------------------------------------------------
// version_skew — positive: config field reaches the rendered output
// ---------------------------------------------------------------------------

/// Gate: `version_skew` surfaces in `moot_estate_ping` data when `ServerConfig`
/// carries a non-empty `version_skew` string. Deleting the
/// `.with_version_skew(config.version_skew)` call in `dispatcher_from_config`
/// will turn this RED.
#[test]
fn version_skew_config_surfaces_in_ping_via_server_loop() {
    let mut cfg = ServerConfig::default_inmemory();
    cfg.version_skew = SKEW_ADVISORY.to_owned();

    let resp = call_via_loop(cfg, "moot_estate_ping");
    let d = data(&resp);

    assert_eq!(
        d["version_skew"].as_str(),
        Some(SKEW_ADVISORY),
        "moot_estate_ping must carry version_skew when ServerConfig.version_skew is set; \
         deleting .with_version_skew(config.version_skew) from run_stdio_loop will turn this RED"
    );
}

/// Gate: `version_skew` surfaces in `moot_estate_status` data when `ServerConfig`
/// carries a non-empty `version_skew` string.
#[test]
fn version_skew_config_surfaces_in_status_via_server_loop() {
    let mut cfg = ServerConfig::default_inmemory();
    cfg.version_skew = SKEW_ADVISORY.to_owned();

    let resp = call_via_loop(cfg, "moot_estate_status");
    let d = data(&resp);

    assert_eq!(
        d["version_skew"].as_str(),
        Some(SKEW_ADVISORY),
        "moot_estate_status must carry version_skew when ServerConfig.version_skew is set; \
         deleting .with_version_skew(config.version_skew) from run_stdio_loop will turn this RED"
    );
}
