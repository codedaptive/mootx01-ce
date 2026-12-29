// reduction_composition/reduce.rs
//
// The `reduce` function.

use crate::reduction_signals::{reduction_score, ReductionCandidate, ReductionQuery};

use super::{ReductionComposition, mmr_diversity_rerank, assembly_expand};

/// Reduce `candidates` under `composition` against `query`, returning the top
/// `limit` in precision order. Steps: weighted sum → stable sort (precision
/// desc, content lexicographic, coarse rank) → optional MMR re-rank → optional
/// assembly expansion → bounded truncate.
pub fn reduce(
    composition: &ReductionComposition,
    query: &ReductionQuery,
    candidates: &[ReductionCandidate],
    limit: usize,
) -> Vec<ReductionCandidate> {
    if candidates.is_empty() || limit == 0 {
        return Vec::new();
    }

    // 1. WEIGHTED SUM per candidate over the per-candidate terms.
    let per_terms = composition.per_candidate_terms();
    let scored: Vec<(ReductionCandidate, f64)> = candidates
        .iter()
        .map(|candidate| {
            let mut sum = 0.0;
            for term in &per_terms {
                if term.weight != 0.0 {
                    sum += term.weight * reduction_score(term.signal, query, candidate);
                }
            }
            (candidate.clone(), sum)
        })
        .collect();

    // 2a. STAMP precision_score onto each candidate so callers (e.g.
    //     precise_recall) can surface the composition score, not the coarse
    //     fusion score, as the reported match score.
    let stamped: Vec<ReductionCandidate> = scored
        .into_iter()
        .map(|(mut c, precision)| {
            c.precision_score = precision;
            c
        })
        .collect();

    // 2b. STABLE SORT on precision_score desc, then a CONTENT-stable tie-break.
    //     The content tie-break (not coarse rank alone) makes the reduce
    //     deterministic across runs: the coarse-grab pool order is itself
    //     unstable run-to-run (random UUIDs break RRF ties), so tie-breaking on
    //     the stable content string removes that dependence. Coarse rank is the
    //     last resort for the degenerate identical-content case.
    let mut stamped = stamped;
    stamped.sort_by(|lhs, rhs| {
        match rhs.precision_score.partial_cmp(&lhs.precision_score)
            .unwrap_or(std::cmp::Ordering::Equal)
        {
            std::cmp::Ordering::Equal => {}
            ord => return ord,
        }
        match lhs.content.cmp(&rhs.content) {
            std::cmp::Ordering::Equal => {}
            ord => return ord,
        }
        lhs.coarse_rank.cmp(&rhs.coarse_rank)
    });
    let mut ranked: Vec<ReductionCandidate> = stamped;

    // 3. MMR RE-RANK (optional, set-level).
    if composition.has_mmr() {
        ranked = mmr_diversity_rerank(&ranked, composition.mmr_lambda);
    }

    // 3b. ASSEMBLY EXPANSION (optional, set-level), over the WHOLE ranked pool
    //     before the truncate so a partner past `limit` is promoted in.
    if composition.has_assembly() {
        ranked = assembly_expand(&ranked);
    }

    ranked.truncate(limit);
    ranked
}
