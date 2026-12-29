// codechi:test zit
//! The sequential build matches its golden digest.

use super::*;

/// Sequential-insert graph and probe results are unchanged by the stored norm.
///
/// GOLDEN values for this exact fixture: 2,000 clustered vectors, 32 dims, seed
/// 0xC0FFEE, index seed 42, 25 probes at k = 10.
// slow: 2,000 sequential inserts at 32 dims, then 25 probes. The graph
// and search goldens pin this fixture, so its size stays. 17-33 s alone
// (serial runs, 2026-11-05, debug build).
#[test]
fn sequential_build_matches_golden() {
    const GOLDEN_GRAPH: u64 = 0x0046_9408_93d6_2255;
    const GOLDEN_SEARCH: u64 = 0xbe43_1857_a643_e48c;

    let data = corpus(0xC0FFEE, 2_025, 32, 40);
    let (rows, probes) = data.split_at(2_000);
    let mut idx = HNSWIndex::new_default();
    for (i, v) in rows.iter().enumerate() {
        idx.insert(format!("item-{i:05}"), "m".into(), v.clone());
    }
    let g = graph_digest(&idx.graph_rows());
    let s = search_digest(&idx, probes, 10);
    println!("sequential golden: graph={g:#018x} search={s:#018x}");
    assert_eq!(g, GOLDEN_GRAPH, "sequential graph changed");
    assert_eq!(s, GOLDEN_SEARCH, "sequential search results changed");
}
