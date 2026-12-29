// admit_recall_pool: admits the lanes' proposals under the ceiling, by the rule in the module header.

use std::collections::HashSet;

use super::RecallPoolAdmission;

/// Admit the lanes' proposals under `ceiling` by the rule in the module
/// header. `locus` and `graph` are ids in rank order; `bm25`, `hamming` and
/// `dense` are `(id, score)` lists in any order (a lane may list an id more
/// than once; the first occurrence in walk order counts).
pub fn admit_recall_pool(
    locus: &[String],
    graph: &[String],
    bm25: &[(String, f32)],
    hamming: &[(String, f32)],
    dense: &[(String, f32)],
    ceiling: usize,
) -> RecallPoolAdmission {
    // The normal path: count the distinct proposals and stop when they fit,
    // without sorting anything.
    let mut distinct: HashSet<&str> = HashSet::new();
    for id in locus.iter().chain(graph.iter()) {
        distinct.insert(id.as_str());
    }
    for (id, _) in bm25.iter().chain(hamming.iter()).chain(dense.iter()) {
        distinct.insert(id.as_str());
    }
    let proposed = distinct.len();
    if proposed <= ceiling {
        return RecallPoolAdmission { proposed, ceiling, dropped: Vec::new(), admitted: None };
    }

    // The drop path: walk the lanes in the fixed order.
    let by_score = |list: &[(String, f32)]| -> Vec<String> {
        let mut sorted: Vec<&(String, f32)> = list.iter().collect();
        sorted.sort_by(|a, b| b.1.total_cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
        sorted.into_iter().map(|(id, _)| id.clone()).collect()
    };
    let walk: Vec<String> = locus
        .iter()
        .cloned()
        .chain(graph.iter().cloned())
        .chain(by_score(bm25))
        .chain(by_score(hamming))
        .chain(by_score(dense))
        .collect();
    let mut seen: HashSet<String> = HashSet::with_capacity(proposed);
    let mut admitted: HashSet<String> = HashSet::with_capacity(ceiling);
    let mut dropped: Vec<String> = Vec::with_capacity(proposed - ceiling);
    for id in walk {
        if !seen.insert(id.clone()) {
            continue;
        }
        if admitted.len() < ceiling {
            admitted.insert(id);
        } else {
            dropped.push(id);
        }
    }
    RecallPoolAdmission { proposed, ceiling, dropped, admitted: Some(admitted) }
}
