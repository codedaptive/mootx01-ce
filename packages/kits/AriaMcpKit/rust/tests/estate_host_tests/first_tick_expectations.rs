//! `FirstTickExpectations`: what the host's first tick must report for each fixture wing.

use super::expected_scan::ExpectedScan;

/// What the host's first tick must report for each wing of the fixture.
pub(super) struct FirstTickExpectations {
    pub(super) alpha: ExpectedScan,
    pub(super) beta: ExpectedScan,
    pub(super) retired: ExpectedScan,
}
