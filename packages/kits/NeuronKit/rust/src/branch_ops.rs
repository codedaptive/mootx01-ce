//! Thin NeuronKit forwards over GeniusLocusKit's COW branch verbs.
//!
//! NeuronKit owns no branch state (B-1); GLK holds the branch registry and
//! substrate. These one-call forwards leave the substrate invariants in GLK,
//! including parent isolation on derivation (I-15), rather than duplicating them.
//!
//! Swift twin: `packages/kits/NeuronKit/Sources/NeuronKit/BranchOps.swift`.

use genius_locus_kit::branches::{BranchError, BranchId, MergeReport};
use genius_locus_kit::{EstateCoordinator, EstateHandle};

/// Derive a COW branch; Swift twin: `NeuronKit.deriveBranch`.
/// Forwards to [`EstateCoordinator::glk_derive_branch`] and returns the new
/// [`BranchId`] for an active branch with lineage depth 1.
///
/// `now` is an `i64` capture instant in epoch **milliseconds**, passed unchanged
/// to GLK capture and stored as the drawer's `filed_at`; the unit authority is
/// `packages/kits/LocusKit/rust/src/drawer.rs:25` (`Drawer.filed_at`).
///
/// # Errors
/// Surfaces GLK's [`BranchError`] unchanged: `ActiveBranchQuotaExceeded`,
/// `EstateNotOpen`, and `Estate` or `Locus` while building the branch snapshot.
pub fn derive_branch(
    coordinator: &mut EstateCoordinator,
    name: impl Into<String>,
    handle: &EstateHandle,
    now: i64,
) -> Result<BranchId, BranchError> {
    coordinator.glk_derive_branch(name, handle, now)
}

/// Promote a branch; Swift twin: `NeuronKit.promoteBranch`.
/// Forwards to [`EstateCoordinator::glk_promote_branch`] and returns the number
/// of post-derivation rows promoted onto the parent, leaving the branch won.
///
/// `now` is an `i64` capture instant in epoch **milliseconds**, passed unchanged
/// to GLK capture and stored as the drawer's `filed_at`; the unit authority is
/// `packages/kits/LocusKit/rust/src/drawer.rs:25` (`Drawer.filed_at`).
///
/// # Errors
/// Surfaces GLK's [`BranchError`] unchanged: `EstateNotOpen`, `NotTracked`,
/// `NotActive`, `Disqualified`, `PromotionTargetMismatch`, or `VerbDispatch`
/// from the coordinator's capture path.
pub fn promote_branch(
    coordinator: &mut EstateCoordinator,
    branch_id: BranchId,
    handle: &EstateHandle,
    now: i64,
) -> Result<usize, BranchError> {
    coordinator.glk_promote_branch(branch_id, handle, now)
}

/// Cherry-pick branch drawers; Swift twin: `NeuronKit.mergeDrawers`.
/// Forwards to [`EstateCoordinator::glk_merge_drawers`], leaving the branch `Merged`.
/// Returns a [`MergeReport`]: `merged` lists requested IDs present in the branch,
/// `skipped` lists absent IDs, and `conflicts` is always empty.
///
/// `now` is an `i64` capture instant in epoch **milliseconds**, passed unchanged
/// to GLK capture and stored as the drawer's `filed_at`; the unit authority is
/// `packages/kits/LocusKit/rust/src/drawer.rs:25` (`Drawer.filed_at`).
///
/// # Errors
/// Surfaces GLK's [`BranchError`] unchanged: `EstateNotOpen`, `NotTracked`,
/// `NotActive`, `Disqualified`, `PromotionTargetMismatch`, or `Locus` from
/// capturing selected rows into the parent.
pub fn merge_drawers(
    coordinator: &mut EstateCoordinator,
    drawer_ids: &[String],
    branch_id: BranchId,
    handle: &EstateHandle,
    now: i64,
) -> Result<MergeReport, BranchError> {
    coordinator.glk_merge_drawers(drawer_ids, branch_id, handle, now)
}
