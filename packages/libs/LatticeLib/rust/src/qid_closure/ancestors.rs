// qid_closure/ancestors.rs — ancestors, the memoized transitive ancestor closure of a Q-ID.

use super::{graph, memo, qid_int};
use std::collections::{BTreeSet, HashMap};

/// The transitive ancestor closure of `qid` over the pinned P31/P279 edge
/// graph, sorted numerically by the integer part of the Q-ID and EXCLUDING
/// `qid` itself. An empty or unknown qid (or unavailable artifact) → `vec![]`.
///
/// Deterministic and pure over the pinned artifact. The result is memoized
/// per distinct qid for the life of the process.
///
/// # Arguments
/// * `qid` — A Wikidata Q-ID, e.g. `"Q146"`.
///
/// # Returns
/// The sorted ancestor Q-IDs, e.g. `["Q336", "Q729", ...]`.
pub fn ancestors(qid: &str) -> Vec<String> {
    if qid.is_empty() {
        return Vec::new();
    }
    let graph = match graph() {
        Some(g) => g,
        None => return Vec::new(),
    };

    // Memo fast path: the closure of a distinct qid is computed once. The BFS
    // runs outside the lock (the lock only guards the map), so concurrent
    // callers for different qids do not serialize on the compute. A lost-update
    // race for the same qid is harmless — the closure is pure, so both threads
    // produce the identical Vec.
    if let Some(cached) = memo().lock().expect("qid-closure memo poisoned").get(qid) {
        return cached.clone();
    }

    let result = compute_closure(qid, &graph.edges);

    memo()
        .lock()
        .expect("qid-closure memo poisoned")
        .insert(qid.to_string(), result.clone());
    result
}

/// Compute the transitive closure of `qid` by breadth-first walk over the
/// direct-edge map, excluding `qid` itself, returned sorted numerically by the
/// integer part of the Q-ID. The walk is iterative and dedupes via `seen`, so
/// any cycle in the source graph terminates.
fn compute_closure(qid: &str, edges: &HashMap<String, Vec<String>>) -> Vec<String> {
    let mut seen: BTreeSet<String> = BTreeSet::new();
    // Seed the frontier with the direct parents of `qid` (not `qid`), so `qid`
    // is excluded from its own closure.
    let mut frontier: Vec<String> = edges.get(qid).cloned().unwrap_or_default();
    while let Some(node) = frontier.pop() {
        // Skip the queried Q-ID itself: a cyclic edge back to `qid`
        // must not include `qid` in its own closure.
        if node == qid { continue; }
        if seen.contains(&node) {
            continue;
        }
        seen.insert(node.clone());
        if let Some(parents) = edges.get(&node) {
            frontier.extend(parents.iter().cloned());
        }
    }
    // Sort numerically by the integer part of the Q-ID. BTreeSet gives
    // lexicographic order, so re-sort into numeric order.
    let mut out: Vec<String> = seen.into_iter().collect();
    out.sort_by(|a, b| qid_int(a).cmp(&qid_int(b)).then_with(|| a.cmp(b)));
    out
}
