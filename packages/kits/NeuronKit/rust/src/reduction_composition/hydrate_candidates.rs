// reduction_composition/hydrate_candidates.rs
//
// The `hydrate_candidates` function.

use crate::reduction_signals::ReductionCandidate;

/// Hydrate a candidate set: fetch each id's body via `hydrate` and return copies
/// carrying that content. Candidates with no body keep their existing content.
/// Order is preserved.
pub(super) fn hydrate_candidates<F>(candidates: &[ReductionCandidate], hydrate: &F) -> Vec<ReductionCandidate>
where
    F: Fn(&[String]) -> std::collections::HashMap<String, String>,
{
    let ids: Vec<String> = candidates.iter().map(|c| c.id.clone()).collect();
    let bodies = hydrate(&ids);
    candidates
        .iter()
        .map(|c| {
            match bodies.get(&c.id) {
                Some(body) if *body != c.content => {
                    let mut copy = c.clone();
                    copy.content = body.clone();
                    copy
                }
                _ => c.clone(),
            }
        })
        .collect()
}
