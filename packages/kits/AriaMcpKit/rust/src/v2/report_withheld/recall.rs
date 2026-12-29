//! The companion recall that counts what the sensitivity ceiling withheld.
use super::enabled::enabled;
use super::record::record;

/// Companion recall uses the recipe's real frame, internal origin and no trace
/// rows. GLK forwards Locus's count; this module never evaluates sensitivity.
pub(crate) fn recall(
    coordinator: &genius_locus_kit::EstateCoordinator,
    handle: &genius_locus_kit::EstateHandle,
    frame: locus_kit::filter::RecallFrame,
    now: i64,
) -> Result<(), ()> {
    if !enabled() { return Ok(()); }
    use genius_locus_kit::recall::*;
    let limit = frame.limit.unwrap_or(50);
    let request = GLKRecallRequest::new(frame, GLKRecallMode::LocusOnly, GLKRecallScoring::Raw,
        limit, RecallFallbackPolicy::AllowDegraded, RecallOrigin::Internal);
    let result = coordinator.recall_scored(handle, request, now).map_err(|_| ())?;
    record(result.withheld_by_sensitivity);
    Ok(())
}
