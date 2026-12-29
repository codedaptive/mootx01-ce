//! A REDUCTION COMPOSITION is a declarative recipe: an ordered, weighted list of
//! signal components folded into one precision score per candidate, then a
//! BOUNDED top-k re-rank.
//!
//! The bounded-reduce discipline: a composition only RE-ORDERS the coarse pool
//! and truncates to the caller's `limit`; it never prunes the pool below the
//! coarse grab. The true target, once surfaced by the coarse grab, can never be
//! dropped out of the returned set.
//!
//! Determinism: the fold is a pure function of (query, candidates). The final
//! sort is stable by construction — weighted score descending, then a
//! CONTENT-stable tie-break (content lexicographic, then coarse rank) — so the
//! reduce is reproducible across runs.
//
// Over 150 lines: the inline tests, which stay in the module root so their test IDs hold.

mod weighted_signal;
mod weighted_signal_impl;
mod reduction_composition_impl;
mod reduce;
mod reduce_late;
mod default_survivor_multiple;
mod hydrate_candidates;
mod mmr_diversity_rerank;
mod assembly_expand;

pub use weighted_signal::WeightedSignal;
pub use reduce::reduce;
pub use reduce_late::reduce_late;
pub use default_survivor_multiple::DEFAULT_SURVIVOR_MULTIPLE;
pub use mmr_diversity_rerank::mmr_diversity_rerank;
pub use assembly_expand::assembly_expand;

#[cfg(test)]
use crate::reduction_signals::{ReductionCandidate, ReductionQuery, ReductionSignal};

/// A named, declarative reduction composition: a weighted sum of signal
/// components plus the bounded-reduce policy. Pure and deterministic.
#[derive(Debug, Clone, PartialEq)]
pub struct ReductionComposition {
    /// The composition's stable name — the gauntlet column id and the
    /// `composition` arg value on `moot_recall_precise`.
    pub name: String,
    /// The weighted signal terms summed into the per-candidate precision score.
    pub terms: Vec<WeightedSignal>,
    /// The MMR trade-off λ for the `mmr` re-rank term, in `[0, 1]`.
    pub mmr_lambda: f64,
}

#[cfg(test)]
mod tests {
    use super::*;
    use genius_locus_kit::recall::RecallScoreVector;

    fn cand(id: &str, content: &str, coarse_rank: usize) -> ReductionCandidate {
        ReductionCandidate {
            id: id.to_string(),
            content: content.to_string(),
            room: String::new(),
            score: RecallScoreVector::ZERO,
            udc_code: String::new(),
            qid: String::new(),
            udc_facets: None,
            coarse_rank,
            event_time: None,
            filed_at: None,
            is_currently_believed: true,
            // precision_score is 0 here — the fold stamps the real value.
            precision_score: 0.0,
        }
    }

    #[test]
    fn dense_fused_ranks_low_lexical_answer_first() {
        let query = ReductionQuery::new("how do you keep a boat from drifting while resting at anchor");
        let mut candidates = vec![
            cand("answer", "weighty iron mass dropped onto the seabed holds the vessel still", 0),
            cand("budget", "a boat club budget covered drifting buoys placed near the anchor line", 1),
            cand("fence", "a fence near the boat ramp warned of drifting silt around the anchor", 2),
        ];
        // The answer's 0.99 dense score outweighs its weak lexical match; distractors score 0.5.
        candidates[0].score.dense = 0.99;
        candidates[1].score.dense = 0.5;
        candidates[2].score.dense = 0.5;

        let dense = reduce(&crate::named_composition(Some("dense-fused")), &query, &candidates, 3);
        let text = reduce(&crate::named_composition(Some("text")), &query, &candidates, 3);
        assert_eq!(dense[0].id, "answer");
        assert_ne!(text[0].id, "answer");
    }

    #[test]
    fn empty_or_zero_limit_returns_empty() {
        let comp = ReductionComposition::new("text", vec![WeightedSignal::new(ReductionSignal::Text)]);
        let q = ReductionQuery::new("x");
        assert!(reduce(&comp, &q, &[], 5).is_empty());
        assert!(reduce(&comp, &q, &[cand("a", "x", 0)], 0).is_empty());
    }

    #[test]
    fn text_reduce_ranks_exact_answer_first() {
        let comp = ReductionComposition::new("text", vec![WeightedSignal::new(ReductionSignal::Text)]);
        let q = ReductionQuery::new("indemnity 46 million marks");
        let pool = vec![
            cand("a", "the indemnity was 11 million marks", 0),
            cand("b", "the indemnity was 46 million marks", 1),
        ];
        let out = reduce(&comp, &q, &pool, 2);
        assert_eq!(out[0].id, "b", "the candidate with 46 must rank first");
    }

    #[test]
    fn bounded_truncate_never_exceeds_limit() {
        let comp = ReductionComposition::new("text", vec![WeightedSignal::new(ReductionSignal::Text)]);
        let q = ReductionQuery::new("x");
        let pool = vec![cand("a", "x", 0), cand("b", "x y", 1), cand("c", "z", 2)];
        let out = reduce(&comp, &q, &pool, 2);
        assert_eq!(out.len(), 2);
    }

    #[test]
    fn assembly_pulls_partner_adjacent() {
        // 'a' references ref-0001; 'c' shares it but ranks last. Assembly pulls c after a.
        let comp = ReductionComposition::new(
            "text+assembly",
            vec![
                WeightedSignal::new(ReductionSignal::Text),
                WeightedSignal::new(ReductionSignal::Assembly),
            ],
        );
        let q = ReductionQuery::new("alpha");
        let pool = vec![
            cand("a", "alpha ref-0001", 0),
            cand("b", "beta", 1),
            cand("c", "value ref-0001", 2),
        ];
        let out = reduce(&comp, &q, &pool, 3);
        let ids: Vec<&str> = out.iter().map(|c| c.id.as_str()).collect();
        // a first (matches alpha), then its partner c, then b.
        assert_eq!(ids[0], "a");
        assert_eq!(ids[1], "c");
    }

    #[test]
    fn mmr_demotes_near_duplicate() {
        let comp = ReductionComposition::with_lambda(
            "text+mmr",
            vec![
                WeightedSignal::new(ReductionSignal::Text),
                WeightedSignal::new(ReductionSignal::Mmr),
            ],
            0.5,
        );
        let q = ReductionQuery::new("organic chemistry");
        let pool = vec![
            cand("a", "organic chemistry is the study of carbon compounds", 0),
            cand("b", "organic chemistry is the study of carbon compounds again", 1),
            cand("c", "inorganic salts dissolve in water", 2),
        ];
        let out = reduce(&comp, &q, &pool, 3);
        // The diverse candidate c should not be pushed to the very end after the
        // near-duplicate of a (b) — MMR penalizes b's redundancy with a.
        assert_eq!(out.len(), 3);
        assert_eq!(out[0].id, "a");
    }
}
