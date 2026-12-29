// context_synthesizer/most_frequent.rs
//
// The `most_frequent` function.

use std::collections::BTreeMap;

/// Most frequent element with ties broken by first appearance.
pub(super) fn most_frequent(values: &[String]) -> Option<String> {
    if values.is_empty() {
        return None;
    }
    let mut counts: BTreeMap<String, usize> = BTreeMap::new();
    let mut first_seen: BTreeMap<String, usize> = BTreeMap::new();
    let mut order = 0usize;
    for v in values {
        *counts.entry(v.clone()).or_insert(0) += 1;
        first_seen.entry(v.clone()).or_insert_with(|| {
            let cur = order;
            order += 1;
            cur
        });
    }
    let mut best: Option<(String, usize, usize)> = None;
    for (k, c) in &counts {
        let fs = first_seen.get(k).copied().unwrap_or(usize::MAX);
        match &best {
            None => best = Some((k.clone(), *c, fs)),
            Some((_, bc, bfs)) => {
                if c > bc || (c == bc && fs < *bfs) {
                    best = Some((k.clone(), *c, fs));
                }
            }
        }
    }
    best.map(|(k, _, _)| k)
}
