/// The fdc-bench input texts as (workload name, text), in run order; the
/// Swift BenchPaths fdcWorkloads holds the same entries.
pub fn fdc_workloads() -> Vec<(&'static str, String)> {
    let long = vec!["The memory substrate combines deterministic classification, bitmap filtering, semantic ranking, graph traversal, temporal scoring, and durable audit records."; 10].join(" ");
    vec![
        ("short_resolved", "graph algorithms and information retrieval".into()),
        ("medium_resolved", "A deterministic local memory system classifies documents, stores fingerprints, and retrieves related evidence with graph centrality and matrix scoring.".into()),
        ("long_mixed", long), ("unresolved", "florble quux zibble wump snarkle".into()),
        ("code", "fn hamming(a: u64, b: u64) -> u32 { (a ^ b).count_ones() }".into()),
    ]
}
