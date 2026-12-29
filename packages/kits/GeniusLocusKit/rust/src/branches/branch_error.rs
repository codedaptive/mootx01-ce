// branch_error.rs — BranchError, the errors a branch verb surfaces, and its
// conversions from estate, LocusKit and verb-dispatch errors.

use locus_kit::error::LocusKitError;
use locus_kit::estate_types::EstateError;

use crate::coordinator::VerbDispatchError;

use super::{BranchId, BranchStatus};

/// Errors a branch verb can surface. The estate-level cases (`Estate`,
/// `Locus`) arise while building/promoting; the kit-level cases are the
/// untracked-branch check, the lifecycle guards (`NotActive`, `Disqualified`,
/// `EmptyDisqualificationReason`) and the E-2 promotion-target guard.
#[derive(Debug)]
pub enum BranchError {
    Estate(EstateError),
    Locus(LocusKitError),
    /// The addressed estate was not open.
    EstateNotOpen,
    /// The branch was not minted by this coordinator.
    NotTracked {
        branch_id: BranchId,
    },
    /// The promotion/merge target is not the branch's parent estate (E-2).
    PromotionTargetMismatch {
        branch_id: BranchId,
    },
    /// A verb-dispatch failure from `capture_with_mode` during promote/merge.
    /// Wraps `VerbDispatchError`: promote/merge capture through the coordinator's
    /// GLK-level path (encode queue, Corpus feed), never the bare `Estate::capture`.
    VerbDispatch(VerbDispatchError),
    /// A promote/merge call addressed a branch that is no longer `Active`
    /// (already won, merged, or discarded). Terminal branches are read-only
    /// history: promoting a discarded branch would resurrect content a
    /// prior decision rejected — the CognitionKit migration benchmark relies
    /// on this to keep disqualified branches unpromotable across the
    /// stateless MCP boundary (CognitionKit C-5).
    NotActive {
        branch_id: BranchId,
        status: BranchStatus,
    },
    /// A promote/merge call addressed a branch that carries a disqualification
    /// marker (see `glk_disqualify_branch`). The branch is still `Active`. The
    /// refusal runs after the `NotActive` check and before the promotion-target
    /// (E-2) check, so no target can receive a disqualified branch's rows.
    /// `reason` is the original reason the branch was disqualified with.
    Disqualified {
        branch_id: BranchId,
        reason: String,
    },
    /// `glk_disqualify_branch` was given a reason that is empty after trimming
    /// whitespace. The branch is left unmarked, so every disqualification
    /// records why it happened.
    EmptyDisqualificationReason {
        branch_id: BranchId,
    },
    /// The coordinator already holds `MAX_ACTIVE_BRANCHES` active branches.
    /// Each active branch retains a full row copy, so admitting more without
    /// bound is a memory-exhaustion vector. Terminal branches free their rows
    /// and don't count.
    ActiveBranchQuotaExceeded {
        active: usize,
        maximum: usize,
    },
}

impl From<EstateError> for BranchError {
    fn from(e: EstateError) -> Self {
        BranchError::Estate(e)
    }
}
impl From<LocusKitError> for BranchError {
    fn from(e: LocusKitError) -> Self {
        BranchError::Locus(e)
    }
}
impl From<VerbDispatchError> for BranchError {
    fn from(e: VerbDispatchError) -> Self {
        BranchError::VerbDispatch(e)
    }
}
