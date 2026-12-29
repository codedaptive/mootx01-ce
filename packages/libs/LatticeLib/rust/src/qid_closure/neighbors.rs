// qid_closure/neighbors.rs — neighbors, the direct parents and children of a Q-ID.

use super::graph;
use std::collections::{BTreeSet, HashMap};
use std::sync::OnceLock;

/// The reverse (parent → direct children) index over the pinned edges, built
/// once per process on first use. Pure over the pinned artifact, so the lazy
/// build is deterministic.
static CHILD_INDEX: OnceLock<HashMap<String, Vec<String>>> = OnceLock::new();

fn child_index() -> &'static HashMap<String, Vec<String>> {
    CHILD_INDEX.get_or_init(|| {
        let mut index: HashMap<String, Vec<String>> = HashMap::new();
        if let Some(g) = graph() {
            for (child, parents) in &g.edges {
                for parent in parents {
                    index.entry(parent.clone()).or_default().push(child.clone());
                }
            }
        }
        index
    })
}

/// The DIRECT neighbors of `qid` over the pinned P31/P279 edge graph, in BOTH
/// directions: its direct parents plus every Q-ID that lists `qid` as a direct
/// parent (its children). Undirected adjacency is what a graph-distance BFS
/// needs — the path between two entities routes through a common ancestor,
/// which requires walking up AND down the taxonomy. This is the vendored
/// adjacency behind SubstrateML's `WikidataAdjacencyProvider` for
/// LatticeDistance §8.3. Empty/unknown qid (or unavailable artifact) → empty.
/// `qid` itself is never a member of its own neighbor set (self-loops are
/// dropped).
pub fn neighbors(qid: &str) -> BTreeSet<String> {
    if qid.is_empty() {
        return BTreeSet::new();
    }
    let graph = match graph() {
        Some(g) => g,
        None => return BTreeSet::new(),
    };
    let mut result: BTreeSet<String> = graph
        .edges
        .get(qid)
        .map(|parents| parents.iter().cloned().collect())
        .unwrap_or_default();
    if let Some(children) = child_index().get(qid) {
        result.extend(children.iter().cloned());
    }
    result.remove(qid);
    result
}
