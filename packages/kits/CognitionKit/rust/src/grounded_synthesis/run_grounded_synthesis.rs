use genius_locus_kit::handle::EstateHandle;
use genius_locus_kit::recall::GLKRecallScoring;
use genius_locus_kit::EstateCoordinator;
use locus_kit::filter::RecallFrame;
use neuron_kit::RecallFrameTuning;

use crate::error::RecipeRunError;

use super::run_grounded_synthesis_impl::run_grounded_synthesis_impl;
use super::GroundedOutput;

/// Run GroundedSynthesis against the estate addressed by `handle`. Sequences
/// the GLK recall verb, NeuronKit `rerank`, and `synthesize`. `tuning`
/// defaults via `RecallFrameTuning::default()` (k=60, λ=0.7, page 50); `now`
/// is explicit, per the determinism rule.
///
/// `now` is epoch milliseconds (the recall clock's unit).
///
/// `cue_terms` drives the lexical RRF lane: when non-empty, drawers are ranked
/// by distinct-cue-term-match count before synthesis. Empty means the
/// input-order recency lane only.
///
/// `cap` truncates the reranked result before synthesis, so the synthesizer's
/// work is bounded by the caller's limit, not the pool size. None means no
/// truncation. The cap is applied after reranking, so the most cue-relevant
/// drawers survive, not the most recent.
///
/// `query` is the raw text for the scored second lane (BM25 + vector via a
/// GLK UnionBest request). The scored lane reaches relevant rows that share no
/// cue terms with the question. None means lexical-only grounding.
// No caller outside CognitionKit. The allow stays because the signature mirrors the
// Swift GroundedSynthesis input and is documented public crate API
// (docs/reference/COGNITIONKIT_INTERFACE.md); a parameter struct would change that API.
#[allow(clippy::too_many_arguments)]
pub fn run_grounded_synthesis(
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
        GLKRecallScoring::Raw, false,
    )
}
