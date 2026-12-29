//! The composable precise-reduction signal components — the building blocks of
//! the reduction ablation harness.
//!
//! Each signal is a PURE, DETERMINISTIC per-candidate scorer in `[0, 1]` over
//! (query, candidate). A candidate carries the dense recall signal (the Step-2
//! `RecallScoreVector`: integer Hamming distance, per-lane bm25/vector/
//! coOccurrence/dense, the lattice anchor) plus the hydrated content.
//!
//! Determinism: no clock, no RNG, no locale-sensitive transform beyond
//! `to_lowercase()`. Every signal is a total function of its inputs.

mod reduction_candidate;
mod reduction_candidate_impl;
mod reduction_query;
mod reduction_query_impl;
mod reduction_signal;
mod reduction_signal_impl;
mod reduction_score;
mod hamming_similarity;
mod lattice_anchor_similarity;
mod qid_closure_adjacency;
mod wikidata_adjacency_provider_for_qid_closure_adjacency;
mod squash;
mod clamp01;
mod temporal_text_score;
mod token_exact_rate;
mod reference_codes;
mod hamming_distance;
mod hamming_distance_for_recall_score_vector;

pub use reduction_candidate::ReductionCandidate;
pub use reduction_query::ReductionQuery;
pub use reduction_signal::ReductionSignal;
pub use reduction_score::reduction_score;
pub use hamming_similarity::hamming_similarity;
pub use lattice_anchor_similarity::lattice_anchor_similarity;
pub use qid_closure_adjacency::QIDClosureAdjacency;
pub use squash::squash;
pub use clamp01::clamp01;
pub use temporal_text_score::temporal_text_score;
pub use token_exact_rate::token_exact_rate;
pub use reference_codes::reference_codes;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hamming_similarity_endpoints() {
        assert_eq!(hamming_similarity(0), 1.0);
        assert_eq!(hamming_similarity(256), 0.0);
        assert_eq!(hamming_similarity(-1), 0.0); // sentinel
    }

    #[test]
    fn lattice_anchor_similarity_cases() {
        // Unanchored query (no UDC, no Q-ID) → neutral.
        assert_eq!(lattice_anchor_similarity("", "", "53", ""), 0.5);
        // Anchored query, fully unanchored candidate → far on both §8.3
        // axes (UDC distance clamps to 1, null Q-ID = 1) → similarity 0.
        assert_eq!(lattice_anchor_similarity("53", "", "", ""), 0.0);
        // Identical UDC without Q-IDs: UDC axis 0, Q-ID axis 1 (null
        // evidence never reads as closeness) → 0.5·0 + 0.5·1 → sim 0.5.
        assert_eq!(lattice_anchor_similarity("53", "", "53", ""), 0.5);
        // Identical Q-ID (empty UDC on both = equal → UDC axis 0) → sim 1.
        assert_eq!(lattice_anchor_similarity("", "Q146", "", "Q146"), 1.0);
        // "53" vs "54": shared prefix 1 over longer 2 = 0.5
        // "53" vs "534": UDC raw (0 + 1)/3, Q-ID axis 1
        // → distance 0.5·(1/3) + 0.5·1 = 2/3 → similarity 1/3.
        assert!((lattice_anchor_similarity("53", "", "534", "") - 1.0 / 3.0).abs() < 1e-9);
    }

    #[test]
    fn squash_monotone() {
        assert_eq!(squash(0.0), 0.0);
        assert!(squash(1.0) < squash(10.0));
    }

    #[test]
    fn temporal_text_markers() {
        assert_eq!(temporal_text_score("this is superseded"), 0.0);
        assert_eq!(temporal_text_score("current as of 2026"), 1.0);
        assert_eq!(temporal_text_score("plain content"), 0.5);
        // stale dominates current
        assert_eq!(temporal_text_score("current but superseded"), 0.0);
    }

    #[test]
    fn reference_codes_extracted() {
        let c = reference_codes("see ref-0042 and REF-0099 here");
        assert!(c.contains("ref-0042"));
        assert!(c.contains("ref-0099"));
        assert_eq!(c.len(), 2);
    }

    #[test]
    fn token_exact_rate_matches_distinctive() {
        assert_eq!(token_exact_rate("value of 46", "the answer is 46"), 1.0);
        assert_eq!(token_exact_rate("value of 46", "the answer is 11"), 0.0);
        assert_eq!(token_exact_rate("just plain words", "anything"), 0.0); // no distinctive
    }
}
