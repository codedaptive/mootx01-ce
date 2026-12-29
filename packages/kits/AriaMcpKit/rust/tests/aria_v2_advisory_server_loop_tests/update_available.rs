use aria_mcp::server::ServerConfig;

use super::support::{call_via_loop, data, fixed_provider, UPDATE_ADVISORY};

// ---------------------------------------------------------------------------
// update_available — positive: config field reaches the rendered output
// ---------------------------------------------------------------------------

/// Gate: `update_available` surfaces in `moot_estate_ping` data when
/// `ServerConfig.update_advisory` carries a provider. Deleting the
/// `.with_update_advisory(config.update_advisory)` call in
/// `dispatcher_from_config` will turn this RED.
#[test]
fn update_advisory_config_surfaces_in_ping_via_server_loop() {
    let mut cfg = ServerConfig::default_inmemory();
    cfg.update_advisory = Some(fixed_provider(UPDATE_ADVISORY));

    let resp = call_via_loop(cfg, "moot_estate_ping");
    let d = data(&resp);

    assert_eq!(
        d["update_available"].as_str(),
        Some(UPDATE_ADVISORY),
        "moot_estate_ping must carry update_available when ServerConfig.update_advisory is set; \
         deleting .with_update_advisory(config.update_advisory) from run_stdio_loop will turn this RED"
    );
}

/// Gate: `update_available` surfaces in `moot_estate_status` data when
/// `ServerConfig.update_advisory` carries a provider.
#[test]
fn update_advisory_config_surfaces_in_status_via_server_loop() {
    let mut cfg = ServerConfig::default_inmemory();
    cfg.update_advisory = Some(fixed_provider(UPDATE_ADVISORY));

    let resp = call_via_loop(cfg, "moot_estate_status");
    let d = data(&resp);

    assert_eq!(
        d["update_available"].as_str(),
        Some(UPDATE_ADVISORY),
        "moot_estate_status must carry update_available when ServerConfig.update_advisory is set; \
         deleting .with_update_advisory(config.update_advisory) from run_stdio_loop will turn this RED"
    );
}
