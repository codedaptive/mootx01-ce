// codechi:test rit
//! EstateHost duty state: `status()` walks notStarted, running and stopped, survives
//! a move and a failed start, and its labels match the admin-estates shape fixture.

use aria_mcp::estate_host::{EstateDutyState, EstateHost, EstateHostOwnership};
use aria_mcp::estate_registry::EstateRegistry;

use crate::hermetic_config::hermetic_config;
use crate::open_transient_mount::open_transient_mount;

use super::support::missing_directory_config;

// ---------------------------------------------------------------------------
// Duty state. `status()` reports the host's place in its life through a clone
// that owns its state: it does not borrow the host, and it keeps reading the
// host after the host moves or stops. The admin listing reads these values
// (ARIA_MCP_INTERFACE.md section 13.1).
// ---------------------------------------------------------------------------

#[test]
fn duty_state_walks_not_started_running_stopped_and_survives_a_move() {
    let registry = EstateRegistry::new_inmemory();
    let mount = open_transient_mount(&registry);
    let estate_id = mount.estate_id;
    let (_pool, config) = hermetic_config(EstateHostOwnership::Host);
    let mut host = EstateHost::new(mount, config);
    let status = host.status();

    assert_eq!(status.estate_id(), estate_id, "the status must name the estate the host serves");
    assert_eq!(
        status.duty_state(),
        EstateDutyState::NotStarted,
        "a host that has not started is notStarted"
    );

    host.start().expect("host must start");
    assert_eq!(status.duty_state(), EstateDutyState::Running, "a started host is running");

    // The host moves to a new binding; the status taken before the move still
    // reads it.
    let mut moved = host;
    assert_eq!(status.duty_state(), EstateDutyState::Running, "a moved host keeps its running state");

    moved.stop();
    assert_eq!(
        status.duty_state(),
        EstateDutyState::Stopped,
        "a stopped host reads stopped through a status taken before the stop"
    );
}

#[test]
fn start_failure_leaves_the_duty_state_stopped() {
    let (_pool, _marker_root, config) = missing_directory_config();
    let registry = EstateRegistry::new_inmemory();
    let mut host = EstateHost::new(open_transient_mount(&registry), config);
    let status = host.status();
    assert_eq!(
        status.duty_state(),
        EstateDutyState::NotStarted,
        "before the first start the host is notStarted"
    );

    assert!(host.start().is_err(), "a marker that cannot be written must fail the start");

    assert_eq!(
        status.duty_state(),
        EstateDutyState::Stopped,
        "a failed start ends stopped: the failure path runs the same stop as a normal shutdown"
    );
}

#[test]
fn duty_state_labels_are_the_shape_fixture_duty_states_in_order() {
    let shape: serde_json::Value = serde_json::from_str(include_str!(
        "../../../Tests/Conformance/aria_admin_estates_shape.json"
    ))
    .expect("the admin-estates shape fixture must parse");
    let fixture: Vec<&str> = shape["dutyStates"]
        .as_array()
        .expect("the fixture must hold a dutyStates array")
        .iter()
        .map(|word| word.as_str().expect("fixture dutyStates are strings"))
        .collect();

    let labels = [
        EstateDutyState::NotStarted,
        EstateDutyState::Starting,
        EstateDutyState::Running,
        EstateDutyState::Stopped,
        EstateDutyState::Unhosted,
    ]
    .map(|state| state.label());

    assert_eq!(
        labels.to_vec(),
        fixture,
        "the five labels, in fixture order, must be the fixture's dutyStates"
    );
}
