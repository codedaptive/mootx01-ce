use genius_locus_kit::handle::EstateHandle;
use genius_locus_kit::recall::GLKRecallScoring;
use genius_locus_kit::EstateCoordinator;
use locus_kit::filter::RecallFrame;
use neuron_kit::RecallFrameTuning;

use crate::error::RecipeRunError;

use super::run_grounded_synthesis_impl::run_grounded_synthesis_impl;
use super::GroundedOutput;

/// Variant for read surfaces that must enforce the provenance-sensitivity axis
/// in addition to the RecallFrame adjective-sensitivity gate.
// No caller outside CognitionKit. The allow stays because the signature mirrors the
// Swift GroundedSynthesis input and is documented public crate API
// (docs/reference/COGNITIONKIT_INTERFACE.md); a parameter struct would change that API.
#[allow(clippy::too_many_arguments)]
pub fn run_grounded_synthesis_with_provenance_gate(
    coord: &EstateCoordinator,
    handle: &EstateHandle,
    frame: RecallFrame,
    tuning: RecallFrameTuning,
    now: i64,
    node_names: &std::collections::HashMap<String, (String, String)>,
    cue_terms: &[String],
    cap: Option<usize>,
    query: Option<&str>,
) -> Result<GroundedOutput, RecipeRunError> {
    run_grounded_synthesis_impl(
        coord, handle, frame, tuning, now, node_names, cue_terms, cap, query,
        GLKRecallScoring::Raw, true,
    )
}
