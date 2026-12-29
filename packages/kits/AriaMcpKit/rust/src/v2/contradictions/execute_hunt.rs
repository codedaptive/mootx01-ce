use super::v2_contradiction_analysis_binding::V2ContradictionAnalysisBinding;
use super::v2_contradiction_analysis_cache::V2ContradictionAnalysisCache;
use super::v2_contradiction_hunt_error::V2ContradictionHuntError;
use super::v2_contradiction_hunt_result::V2ContradictionHuntResult;
use super::v2_read_only_contradiction_hunt_source::V2ReadOnlyContradictionHuntSource;

/// Run the read-only source exactly once and retain its selection result. This
/// is intentionally separate from proposal resolution, so a proposal cannot
/// trigger a second analysis pass.
pub fn execute_hunt(
    source: &dyn V2ReadOnlyContradictionHuntSource,
    cache: &mut V2ContradictionAnalysisCache,
    analysis_ref: String,
    candidate_ids: Vec<String>,
    binding: V2ContradictionAnalysisBinding,
    now_ms: i64,
) -> Result<V2ContradictionHuntResult, V2ContradictionHuntError> {
    let findings = source.hunt(&binding).map_err(V2ContradictionHuntError::Source)?;
    cache
        .store_hunt(analysis_ref, candidate_ids, binding, findings, now_ms)
        .map_err(V2ContradictionHuntError::Cache)
}
