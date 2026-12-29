// reduction_composition/reduce_late.rs
//
// The `reduce_late` function.

use crate::reduction_signals::{reduction_score, ReductionCandidate, ReductionQuery};

use super::{ReductionComposition, reduce};
use super::hydrate_candidates::hydrate_candidates;

/// NARROW-THEN-HYDRATE reduce — the dense-first body-saving path. Runs the
/// composition's BODY-FREE signals over the whole wide pool, narrows to a
/// bounded survivor set on that dense score, and only then hydrates the
/// survivors' bodies (via `hydrate`) to evaluate the content signals.
///
/// `hydrate` is a synchronous closure (id set → id→body map) because the GLK
/// recall path runs synchronously.
pub fn reduce_late<F>(
    composition: &ReductionComposition,
    query: &ReductionQuery,
    candidates: &[ReductionCandidate],
    limit: usize,
    survivor_multiple: usize,
    hydrate: F,
) -> Vec<ReductionCandidate>
where
    F: Fn(&[String]) -> std::collections::HashMap<String, String>,
{
    if candidates.is_empty() || limit == 0 {
        return Vec::new();
    }

    // PURE-DENSE shortcut: the composition needs no content. `reduce` SELECTS
    // the final top-k body-free, then we hydrate the SELECTED top-k (≈ `limit`
    // records, not the wide pool) for OUTPUT — the two-lane principle.
    if !composition.needs_content() {
        let selected = reduce(composition, query, candidates, limit);
        return hydrate_candidates(&selected, &hydrate);
    }

    // No dense signal to narrow on: hydrate the whole pool, then reduce.
    if composition.dense_per_candidate_terms().is_empty() {
        let hydrated = hydrate_candidates(candidates, &hydrate);
        return reduce(composition, query, &hydrated, limit);
    }

    // MIXED: rank the pool body-free on the dense terms, keep the top
    // survivors, hydrate only those, then run the FULL composition on them.
    let dense_terms = composition.dense_per_candidate_terms();
    let mut dense_scored: Vec<(ReductionCandidate, f64)> = candidates
        .iter()
        .map(|candidate| {
            let mut sum = 0.0;
            for term in &dense_terms {
                if term.weight != 0.0 {
                    sum += term.weight * reduction_score(term.signal, query, candidate);
                }
            }
            (candidate.clone(), sum)
        })
        .collect();
    // Stable dense sort: dense score desc, then coarse rank asc (bodies are
    // empty here, so the content tie-break is not available pre-hydration).
    dense_scored.sort_by(|lhs, rhs| {
        match rhs.1.partial_cmp(&lhs.1).unwrap_or(std::cmp::Ordering::Equal) {
            std::cmp::Ordering::Equal => lhs.0.coarse_rank.cmp(&rhs.0.coarse_rank),
            ord => ord,
        }
    });
    let dense_ranked: Vec<ReductionCandidate> = dense_scored.into_iter().map(|(c, _)| c).collect();

    // Bounded survivor set: a few× the limit, never below `limit`, never above
    // the pool. Use saturating_mul to avoid integer overflow when limit and
    // survivor_multiple are both large: debug-mode wrapping panics, release-mode
    // wrap produces a silently wrong negative count. Saturates at usize::MAX then
    // clamps to pool size.
    let survivor_count = candidates
        .len()
        .min(limit.max(limit.saturating_mul(survivor_multiple.max(1))));
    let survivors: Vec<ReductionCandidate> = dense_ranked.into_iter().take(survivor_count).collect();

    let hydrated = hydrate_candidates(&survivors, &hydrate);
    reduce(composition, query, &hydrated, limit)
}
