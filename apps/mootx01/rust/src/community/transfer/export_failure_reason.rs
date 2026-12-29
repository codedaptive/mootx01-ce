//! `ExportFailure::reason`: the failed export job's reason code. Its tests
//! are in export_failure_tests.rs.

use super::export_failure::ExportFailure;
use super::transfer_constants::{DESTINATION_EXISTS, UNEXPECTED_FAILURE};

impl ExportFailure {
    /// `destination-exists` for a target that exists, else
    /// `unexpected-failure`.
    pub fn reason(&self) -> &'static str {
        match self {
            Self::TargetExists => DESTINATION_EXISTS,
            Self::Estate => UNEXPECTED_FAILURE,
        }
    }
}
