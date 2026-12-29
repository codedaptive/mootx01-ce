use genius_locus_kit::EstateHandle;

use super::{execute_precise_recall_under, V2PreciseRecallData, V2PreciseRecallFailure, V2RecallLensRequest};

/// Execute the typed precise-recall core and project its direct lower-kit
/// output for v2. `pool` is the candidate pool size: the decoder admits a
/// positive integer, absent means `cognition_kit::PRECISE_DEFAULT_POOL`, and
/// the runner caps it at 500 before handing it to the recipe, as Swift does.
/// Every argument (filter, wing, composition) is checked before the first
/// estate read. No sensitivity ceiling is applied; see
/// [`execute_precise_recall_under`].
pub fn execute_precise_recall(
    coordinator: &genius_locus_kit::EstateCoordinator,
    handle: &EstateHandle,
    request: &V2RecallLensRequest,
    now_millis: i64,
) -> Result<V2PreciseRecallData, V2PreciseRecallFailure> {
    execute_precise_recall_under(coordinator, handle, request, now_millis, None)
}
