// branch_status.rs — BranchStatus, the lifecycle state of a COW branch.

/// Lifecycle state of a COW branch. Valid transitions:
/// `Active -> Won | Merged | Discarded`. A terminal transition keeps the
/// branch in the coordinator registry as a status shell; the copied rows are
/// released on that transition (`EstateBranch::release_rows`).
///
/// Disqualification is NOT a status. It is an optional reason stored beside
/// this status (see `EstateBranch::disqualification_reason`), so a
/// disqualified branch remains `Active` until it is discarded.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BranchStatus {
    Active,
    Won,
    Merged,
    Discarded,
}
