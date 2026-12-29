// codechi:test zit
//! Validation test of the per-estate host (EstateHost). A measured time
//! compared with a bound is a validation test (S-470 item 1, S-481 item 2).
//!
//! The EstateHost contract is ARIA_MCP_SPEC.md §11.7 Estate hosts and mounts;
//! the case numbering and the other cases are in the unit program
//! (`tests/estate_host_tests.rs`) and the integration program
//! (`tests/integration/estate_host_tests.rs`).

use std::time::{Duration, Instant};

use aria_mcp::estate_host::{EstateHost, EstateHostOwnership};
use aria_mcp::estate_registry::EstateRegistry;

use crate::hermetic_config::hermetic_config;
use crate::open_transient_mount::open_transient_mount;

#[test]
fn t02_stop_returns_within_five_seconds_while_workers_sleep_on_long_cadences() {
    let registry = EstateRegistry::new_inmemory();
    let (_pool, mut config) = hermetic_config(EstateHostOwnership::Host);
    config.duty_cadence_secs = 3600;
    config.fast_cadence_secs = 3600;
    let mut host = EstateHost::new(open_transient_mount(&registry), config);
    host.start().expect("host must start");
    assert!(
        host.live_worker_count() > 0,
        "workers must be live, asleep on their cadence, when stop is issued"
    );

    let issued = Instant::now();
    let report = host.stop();
    let elapsed = issued.elapsed();

    assert!(
        elapsed < Duration::from_secs(5),
        "stop must interrupt the sleeps; it took {elapsed:?}"
    );
    assert_eq!(report.live_workers_at_close, 0, "no worker may still be live at close");
}
