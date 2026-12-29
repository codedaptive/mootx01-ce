// tournament_live/disqualified_branch.rs
//
// The `DisqualifiedBranch` struct.

use crate::benchmark_live::BenchmarkReport;

use super::DisqualificationReason;

/// A branch excluded by the zero-silent-loss gate, retained with its reason
/// and report so the disqualification is visible and auditable.
#[derive(Debug, Clone, PartialEq)]
pub struct DisqualifiedBranch {
    pub branch_id: String,
    pub reason: DisqualificationReason,
    pub report: BenchmarkReport,
}
