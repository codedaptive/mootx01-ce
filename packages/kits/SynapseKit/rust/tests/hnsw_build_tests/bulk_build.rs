// codechi:test zit
//! The parallel bulk build: identical across runs and thread counts, recall no
//! worse than sequential, duplicates and wrong dimensions.

use super::*;

/// Bulk-build digests (graph, search) for `data` split into rows + probes.
fn bulk_digests(rows: &[Vec<f32>], probes: &[Vec<f32>], threads: usize) -> (u64, u64) {
    let items = rows
        .iter()
        .enumerate()
        .map(|(i, v)| (format!("item-{i:05}"), "m".to_string(), v.clone()))
        .collect();
    let mut idx = HNSWIndex::new_default();
    idx.build_bulk(items, threads);
    (graph_digest(&idx.graph_rows()), search_digest(&idx, probes, 10))
}

/// Each bulk build matches the pinned graph and search digests across two
/// runs at each thread count (1 runs inline).
///
/// 3,000 rows span 12 batches of HNSW_BUILD_BATCH = 256, so frozen-graph
/// search, in-batch exact candidates, entry-point promotion inside a batch and
/// back-edge shrinks across batches are all exercised. GOLDEN values pin the
/// bulk graph and search results for this fixture.
// slow: ten bulk builds of 3,000 rows (threads 1, 2, 3, 8 and 17, twice each).
// The graph and search goldens pin the size; fewer builds would drop a thread
// count or repeat-run case. The 97-99 s alone figure covers eleven builds
// (serial runs, 2026-11-05, debug build).
#[test]
fn bulk_build_is_identical_across_runs_and_thread_counts() {
    const GOLDEN_GRAPH: u64 = 0x7798_dde1_32ba_0621;
    const GOLDEN_SEARCH: u64 = 0x3e3a_2f8c_1e49_c635;

    let data = corpus(0xB01C, 3_025, 32, 40);
    let (rows, probes) = data.split_at(3_000);
    for threads in [1, 2, 3, 8, 17] {
        for run in 0..2 {
            let (graph, search) = bulk_digests(rows, probes, threads);
            println!("bulk golden: graph={graph:#018x} search={search:#018x} threads={threads} run={run}");
            assert_eq!(graph, GOLDEN_GRAPH, "bulk graph changed at threads={threads} run={run}");
            assert_eq!(search, GOLDEN_SEARCH, "bulk search results changed at threads={threads} run={run}");
        }
    }
}

/// Exact top-k row indices by cosine similarity (rows are unit length).
fn exact_top_k(rows: &[Vec<f32>], probe: &[f32], k: usize) -> Vec<usize> {
    let mut scored: Vec<(f32, usize)> = rows
        .iter()
        .enumerate()
        .map(|(i, v)| (v.iter().zip(probe).map(|(a, b)| a * b).sum::<f32>(), i))
        .collect();
    scored.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap().then(a.1.cmp(&b.1)));
    scored.into_iter().take(k).map(|(_, i)| i).collect()
}

/// recall@k of `idx` over `probes` against their precomputed brute-force top-k.
fn recall_at_k(idx: &HNSWIndex, probes: &[Vec<f32>], truth: &[Vec<usize>], k: usize) -> f64 {
    let mut hits = 0usize;
    for (probe_index, p) in probes.iter().enumerate() {
        let got: std::collections::HashSet<usize> = idx
            .search(p, "m", k)
            .expect("search")
            .into_iter()
            .map(|m| m.item_id["item-".len()..].parse::<usize>().unwrap())
            .collect();
        hits += truth[probe_index].iter().filter(|i| got.contains(i)).count();
    }
    hits as f64 / (probes.len() * k) as f64
}

/// The bulk graph's recall@10 against brute force is no worse than the
/// one-row-at-a-time graph's, on the same rows in the same order.
// slow: a sequential and a 4-thread bulk build of 6,000 rows at 48 dims,
// then 100 recall probes against a shared brute-force oracle. Keep the
// size: smaller corpora risk saturating both recalls, making >= vacuous.
// ~49 s alone (serial runs, 2026-11-05, debug build).
#[test]
fn bulk_build_recall_is_no_worse_than_sequential() {
    let data = corpus(0x2EC4, 6_100, 48, 60);
    let (rows, probes) = data.split_at(6_000);

    let mut seq = HNSWIndex::new_default();
    for (i, v) in rows.iter().enumerate() {
        seq.insert(format!("item-{i:05}"), "m".into(), v.clone());
    }
    println!("bulk recall: sequential build done");
    let mut bulk = HNSWIndex::new_default();
    bulk.build_bulk(
        rows.iter()
            .enumerate()
            .map(|(i, v)| (format!("item-{i:05}"), "m".to_string(), v.clone()))
            .collect(),
        4,
    );
    println!("bulk recall: bulk build done");
    // Both indexes see the same rows and probes, so their exact oracle is shared.
    let truth: Vec<Vec<usize>> = probes.iter().map(|p| exact_top_k(rows, p, 10)).collect();
    println!("bulk recall: oracle done");
    let r_seq = recall_at_k(&seq, probes, &truth, 10);
    let r_bulk = recall_at_k(&bulk, probes, &truth, 10);
    println!("recall@10 sequential={r_seq:.4} bulk={r_bulk:.4}");
    assert!(r_bulk >= r_seq, "bulk recall {r_bulk} below sequential {r_seq}");
}

/// Upsert and dimension rules match `insert`: a repeated item_id keeps its
/// LAST vector, and a vector of the wrong dimension is skipped.
#[test]
fn bulk_build_keeps_last_duplicate_and_skips_wrong_dimension() {
    let items = vec![
        ("a".to_string(), "m".to_string(), vec![1.0, 0.0, 0.0]),
        ("b".to_string(), "m".to_string(), vec![0.0, 1.0, 0.0]),
        ("a".to_string(), "m".to_string(), vec![0.0, 0.0, 1.0]),
        ("c".to_string(), "m".to_string(), vec![1.0, 1.0]),
    ];
    let mut idx = HNSWIndex::new_default();
    idx.build_bulk(items, 2);
    assert_eq!(idx.live_count(), 2, "a (last occurrence) and b; c has the wrong dimension");
    assert_eq!(idx.total_count(), 2, "the superseded 'a' row is never admitted");
    let hit = idx.search(&[0.0, 0.0, 1.0], "m", 1).expect("search");
    assert_eq!(hit[0].item_id, "a");
    assert_eq!(hit[0].distance, 0, "'a' carries its LAST vector");
}
