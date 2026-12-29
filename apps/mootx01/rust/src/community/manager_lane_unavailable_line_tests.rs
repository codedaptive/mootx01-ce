// codechi:test zit
//! Unit tests for `manager_lane_unavailable_line`: the expected lines are
//! Swift's `"manager lane unavailable: \(error)"` for its
//! `ManagerLaneFileError(call:code:)` struct, written out by hand.

use super::manager_lane_unavailable_line;
use crate::community::manager_lane::ManagerLaneFileError;

#[test]
fn lane_line_matches_swift_struct_description() {
    let error = ManagerLaneFileError { call: "bind", code: 48 };
    assert_eq!(
        manager_lane_unavailable_line("manager lane", &error),
        "manager lane unavailable: ManagerLaneFileError(call: \"bind\", code: 48)"
    );
}

#[test]
fn setup_control_line_matches_swift_struct_description() {
    let error = ManagerLaneFileError { call: "write", code: 13 };
    assert_eq!(
        manager_lane_unavailable_line("manager lane setup-control port", &error),
        "manager lane setup-control port unavailable: ManagerLaneFileError(call: \"write\", code: 13)"
    );
}
