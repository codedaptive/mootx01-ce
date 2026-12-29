//! COW (copy-on-write) branch surface: the verbs that derive, promote, merge,
//! discard and read branches.
//!
//! Branches are minted by verbs on the kit (`impl EstateCoordinator` in the
//! `glk_*` pieces under `branches/`) and retained in the coordinator's
//! `branches` registry through every
//! lifecycle state (GLK SPEC I-7: the audit trail must stay reachable). A branch is a
//! logical copy of a parent estate at derivation time, backed by a fresh
//! in-memory `locus_kit::Estate`. The
//! parent is NEVER modified by derivation or by captures into the branch;
//! rows reach the parent only via an explicit `glk_promote_branch` (all
//! post-derivation rows) or `glk_merge_drawers` (a cherry-picked subset).
//!
//! `EstateBranch` is declared here so every piece (its own impl blocks and the
//! coordinator's branch verbs) reaches its private fields.

use std::collections::BTreeSet;

use locus_kit::estate::Estate;

mod branch_error;
mod branch_id;
mod branch_score;
mod branch_status;
mod differential_report;
mod estate_branch_accessors;
mod estate_branch_build;
mod estate_branch_capture_frame;
mod estate_branch_lifecycle;
mod estate_branch_row_reads;
mod max_active_branches;
mod merge_report;
// MARK: - Branch verbs on the kit (parity of the Swift branch verbs in Verbs/GeniusLocusKit+glkDeriveBranch.swift and +glkPromoteBranch.swift)
mod branch_handle_for;
mod glk_derive_branch;
mod glk_discard_branch;
mod glk_disqualify_branch;
mod glk_merge_drawers;
mod glk_promote_branch;
#[cfg(test)]
mod disqualify_tests;
#[cfg(test)]
mod lifecycle_tests;
#[cfg(test)]
mod promote_encode_tests;
#[cfg(test)]
mod quota_and_stamp_tests;
#[cfg(test)]
mod test_support;
#[cfg(test)]
mod wing_integrity_tests;

pub use branch_error::BranchError;
pub use branch_id::BranchId;
pub use branch_score::BranchScore;
pub use branch_status::BranchStatus;
pub use differential_report::DifferentialReport;
pub use max_active_branches::MAX_ACTIVE_BRANCHES;
pub use merge_report::MergeReport;

/// A read-write COW branch backed by a fresh in-memory estate. Minted and
/// retained by `EstateCoordinator`.
pub struct EstateBranch {
    pub branch_id: BranchId,
    pub name: String,
    pub lineage_depth: usize,
    /// The branch's own estate — captures land here only.
    branch_estate: Estate,
    /// The parent estate (Arc-shares the parent's store). `promote` /
    /// `merge_drawers` write here; nothing else does (GLK SPEC I-7).
    parent_estate: Estate,
    /// Branch-estate IDs copied from the parent at derivation. Any branch ID
    /// not in this set was captured after derivation ("new in branch").
    snapshot_ids: BTreeSet<String>,
    status: BranchStatus,
    /// Reason recorded by `glk_disqualify_branch`, or `None` when the branch is
    /// not disqualified. This field is the only place the marker lives:
    /// `is_disqualified()` is computed from it. The marker is deliberately not
    /// a stored Bool and not a bitmap bit: `EstateBranch` is not a persisted
    /// entity, and a bit beside a separate reason string would be two fields
    /// that can disagree. The marker is orthogonal to `status`. A disqualified
    /// branch stays `Active` and keeps its rows until discard, and
    /// `set_discarded` clears it. It is not persisted, so it lasts only as long
    /// as the coordinator instance that holds the branch.
    disqualification_reason: Option<String>,
}
