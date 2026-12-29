use genius_locus_kit::handle::EstateHandle;
use genius_locus_kit::recall::GLKRecallScoring;
use genius_locus_kit::EstateCoordinator;
use locus_kit::filter::RecallFrame;
use neuron_kit::RecallFrameTuning;

use crate::error::RecipeRunError;

use super::run_grounded_synthesis_impl::run_grounded_synthesis_impl;
use super::GroundedOutput;

/// Public synthesis variant. It keeps the provenance gate and uses the
/// query-aware matrix scorer, so the raw UnionBest locus-first merge cannot
/// promote recent unrelated rows above an older relevant row.
// The signature mirrors the Swift GroundedSynthesis input, and AriaMcpKit calls it with
// ten positional arguments, in
// AriaMcpKit/rust/src/v2/orchestration_lower/selected_orchestration_lower_v2_orchestration_provider.rs;
// a parameter struct would break that cross-kit caller.
#[allow(clippy::too_many_arguments)]
pub fn run_grounded_synthesis_with_provenance_gate_and_scoring(
    coord: &EstateCoordinator,
    handle: &EstateHandle,
    frame: RecallFrame,
    tuning: RecallFrameTuning,
    now: i64,
    node_names: &std::collections::HashMap<String, (String, String)>,
    cue_terms: &[String],
    cap: Option<usize>,
    query: Option<&str>,
    scoring: GLKRecallScoring,
) -> Result<GroundedOutput, RecipeRunError> {
    run_grounded_synthesis_impl(
        coord, handle, frame, tuning, now, node_names, cue_terms, cap, query,
        scoring, true,
    )
}
