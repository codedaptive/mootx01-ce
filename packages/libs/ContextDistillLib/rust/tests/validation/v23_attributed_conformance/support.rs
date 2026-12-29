//! The full-row conformance runner for the v23.2 beds, from the shared copy in tests/shared/v23_full_row.rs.

#[path = "../../shared/v23_full_row.rs"]
mod v23_full_row;

pub(super) use v23_full_row::run_v23_full_row_conformance;
