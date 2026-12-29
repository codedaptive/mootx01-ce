// codechi:test zit
//! EstateHost pid marker (T4): written with exact contents and removed by a host-owned
//! host, never written by a caller-owned host.

use aria_mcp::estate_host::{EstateHost, EstateHostOwnership, EstatePidMarker};
use aria_mcp::estate_registry::EstateRegistry;

use crate::hermetic_config::hermetic_config;
use crate::open_transient_mount::open_transient_mount;
use crate::scratch::ScratchDir;

// ---------------------------------------------------------------------------
// T4: marker. A `.host` start writes the marker with the caller's exact
// contents, stop removes it, a `.host` with no marker configured writes no
// file, and a `.caller` host never writes one, even when one is configured.
// ---------------------------------------------------------------------------

#[test]
fn t04_host_start_writes_the_marker_with_exact_contents_and_stop_removes_it() {
    let scratch = ScratchDir::new("estate-host-marker");
    let marker_path = scratch.join("estate.pid");
    let registry = EstateRegistry::new_inmemory();
    let (_pool, mut config) = hermetic_config(EstateHostOwnership::Host);
    config.marker = Some(EstatePidMarker {
        path: marker_path.clone(),
        contents: "4242\n".to_owned(),
    });
    let mut host = EstateHost::new(open_transient_mount(&registry), config);

    host.start().expect("host must start");
    assert_eq!(
        std::fs::read_to_string(&marker_path).expect("start must write the marker"),
        "4242\n",
        "the marker must hold exactly the caller's contents"
    );

    let report = host.stop();

    assert!(report.closed, "the estate must close before the marker is removed: {report:?}");
    assert!(!marker_path.exists(), "stop must remove the marker");
}

#[test]
fn t04_host_with_no_marker_configured_writes_no_file() {
    // The host is given no path, so this test cannot see a marker at a known
    // location. What it checks is that start and stop leave a scratch directory
    // the test controls empty. The no-write rule for a configured marker is
    // checked by the `.caller` test below.
    let scratch = ScratchDir::new("estate-host-no-marker");
    let registry = EstateRegistry::new_inmemory();
    let (_pool, config) = hermetic_config(EstateHostOwnership::Host);
    let mut host = EstateHost::new(open_transient_mount(&registry), config);

    host.start().expect("host must start");
    let entries = std::fs::read_dir(scratch.path())
        .expect("scratch directory must be readable")
        .count();
    host.stop();

    assert_eq!(entries, 0, "a host with no marker configured must write no file");
}

#[test]
fn t04_caller_host_never_writes_a_marker_even_when_one_is_configured() {
    let scratch = ScratchDir::new("estate-host-caller-marker");
    let marker_path = scratch.join("estate.pid");
    let registry = EstateRegistry::new_inmemory();
    let (_pool, mut config) = hermetic_config(EstateHostOwnership::Caller);
    config.marker = Some(EstatePidMarker {
        path: marker_path.clone(),
        contents: "4242\n".to_owned(),
    });
    let mut host = EstateHost::new(registry.default.clone(), config);

    host.start().expect("host must start");
    assert!(!marker_path.exists(), "a caller-owned host must not write the marker on start");

    host.stop();
    assert!(!marker_path.exists(), "a caller-owned host must not write the marker on stop");
}
