//! `manager_lane_unavailable_line`: the stderr line for a manager lane
//! listener that cannot start.

use crate::community::manager_lane::ManagerLaneFileError;

/// `"<label> unavailable: <error>"`, with the error spelled as Swift's
/// `"\(error)"` spells its `ManagerLaneFileError(call:code:)` struct
/// (CommunityResidentMain+ManagerLane.swift), so both ports print the same
/// bytes. The line carries only the call name, a `&'static str` from the
/// code, and the errno, never a code, challenge, password or token.
pub fn manager_lane_unavailable_line(label: &str, error: &ManagerLaneFileError) -> String {
    format!("{label} unavailable: ManagerLaneFileError(call: \"{}\", code: {})", error.call, error.code)
}

#[cfg(test)] #[path = "manager_lane_unavailable_line_tests.rs"] mod tests;
