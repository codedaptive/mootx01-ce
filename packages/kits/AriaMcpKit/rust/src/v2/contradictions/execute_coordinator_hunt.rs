use std::sync::{Arc, Mutex};

use uuid::Uuid;

use super::hunt_from_coordinator::hunt_from_coordinator;
use super::v2_contradiction_analysis_binding::V2ContradictionAnalysisBinding;
use super::v2_contradiction_analysis_cache::V2ContradictionAnalysisCache;
use super::v2_contradiction_hunt_result::V2ContradictionHuntResult;

pub fn execute_coordinator_hunt(
    coordinator: &Arc<Mutex<genius_locus_kit::coordinator::EstateCoordinator>>,
    handle: &genius_locus_kit::handle::EstateHandle,
    cache: &mut V2ContradictionAnalysisCache,
    binding: V2ContradictionAnalysisBinding,
    limit: usize,
    now_ms: i64,
) -> Result<V2ContradictionHuntResult, String> {
    let findings = hunt_from_coordinator(coordinator, handle, &binding, limit, now_ms)?;
    let analysis_ref = format!("analysis_{}", Uuid::new_v4().hyphenated());
    let candidate_ids = findings.iter().map(|_| format!("candidate_{}", Uuid::new_v4().hyphenated())).collect();
    cache.store_hunt(analysis_ref, candidate_ids, binding, findings, now_ms).map_err(|error| format!("analysis retention failed: {error:?}"))
}
