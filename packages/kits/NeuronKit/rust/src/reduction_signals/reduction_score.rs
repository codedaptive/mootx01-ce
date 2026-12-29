// reduction_signals/reduction_score.rs
//
// The `reduction_score` function.

use crate::query_precision::{query_precision, DEFAULT_DISTINCTIVE_BONUS};

use super::{
    ReductionCandidate, ReductionQuery, ReductionSignal, hamming_similarity,
    lattice_anchor_similarity, squash, clamp01, temporal_text_score, token_exact_rate,
};
use super::hamming_distance::HammingDistance;

/// Score `candidate` under `signal` against `query`, in `[0, 1]`. For the
/// set-level signals (`mmr`, `assembly`) this returns the neutral 0.5 (they are
/// applied by the composition fold).
pub fn reduction_score(
    signal: ReductionSignal,
    query: &ReductionQuery,
    candidate: &ReductionCandidate,
) -> f64 {
    match signal {
        ReductionSignal::Text => {
            query_precision(&query.text, &candidate.content, DEFAULT_DISTINCTIVE_BONUS) as f64
        }
        ReductionSignal::Hamming => hamming_similarity(candidate.score.hamming_distance()),
        ReductionSignal::Matrix => clamp01(candidate.score.co_occurrence as f64),
        ReductionSignal::Lattice => lattice_anchor_similarity(
            &query.udc_code, &query.qid, &candidate.udc_code, &candidate.qid),
        ReductionSignal::Bm25 => squash(candidate.score.bm25 as f64),
        ReductionSignal::Vector => clamp01(candidate.score.vector as f64),
        ReductionSignal::Dense => clamp01(candidate.score.dense as f64),
        ReductionSignal::TokenExact => token_exact_rate(&query.text, &candidate.content),
        ReductionSignal::TemporalState => {
            if candidate.is_currently_believed {
                1.0
            } else {
                0.0
            }
        }
        ReductionSignal::TemporalText => temporal_text_score(&candidate.content),
        ReductionSignal::Mmr | ReductionSignal::Assembly => 0.5,
    }
}
