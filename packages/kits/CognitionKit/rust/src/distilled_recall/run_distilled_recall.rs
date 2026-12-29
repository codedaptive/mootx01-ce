//! The distilled-recall entry point without a learned scorer.

use context_distill_lib::complete_content::ReferenceExpansionLimits;
use genius_locus_kit::coordinator::EstateCoordinator;
use genius_locus_kit::handle::EstateHandle;

use crate::error::DistilledRecallError;

use super::{run_distilled_recall_with_compression, DistilledRecallInput, DistilledRecallOutput};

// MARK: - Recipe body

/// Run distilled recall with caller-supplied epoch-millisecond `now` and expansion limits.
/// Limits reach ContextDistiller; the v23 converter does not consume them.
/// Learned compression receives `now` unchanged, without a recipe-owned clock.
pub fn run_distilled_recall(
    input: &DistilledRecallInput,
    coord: &EstateCoordinator,
    handle: &EstateHandle,
    now: i64,
    limits: ReferenceExpansionLimits,
) -> Result<DistilledRecallOutput, DistilledRecallError> {
    run_distilled_recall_with_compression(input,coord,handle,now,limits,None)
}
