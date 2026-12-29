// codechi:test zit
//! A host-owned start whose marker cannot be written fails, closes the estate and
//! refuses a restart.

use aria_mcp::estate_host::EstateHost;
use aria_mcp::estate_registry::EstateRegistry;

use crate::open_transient_mount::open_transient_mount;

use super::support::{coordinator_holds, missing_directory_config};

// ---------------------------------------------------------------------------
// Start failure. A host-owned host whose marker cannot be written fails its
// start. The failed start closes the estate, and a later start is refused. The
// marker's directory does not exist, so the marker write is the step that fails.
// ---------------------------------------------------------------------------

#[test]
fn start_failure_closes_a_host_owned_estate() {
    let (_pool, _marker_root, config) = missing_directory_config();
    let registry = EstateRegistry::new_inmemory();
    let mount = open_transient_mount(&registry);
    let handle = mount.handle;
    let mut host = EstateHost::new(mount, config);

    assert!(host.start().is_err(), "a marker that cannot be written must fail the start");
    assert!(
        !coordinator_holds(&registry, &handle),
        "a failed start must close the host-owned estate"
    );
}

#[test]
fn start_failure_refuses_a_restart_as_stopped() {
    let (_pool, _marker_root, config) = missing_directory_config();
    let registry = EstateRegistry::new_inmemory();
    let mut host = EstateHost::new(open_transient_mount(&registry), config);

    assert!(host.start().is_err(), "a marker that cannot be written must fail the start");
    let message = host
        .start()
        .expect_err("a start after a failed start must be refused");
    assert!(
        message.contains("stopped"),
        "the refusal must say the host is stopped, got: {message}"
    );
}
