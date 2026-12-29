// BenchPaths/fdcWorkloads.swift
//
// Shared fdc-bench workload inputs.

/// The fdc-bench input texts; the Rust lib's `fdc_workloads()` holds the same entries.
public let fdcWorkloads: [(name: String, text: String)] = [
    ("short_resolved", "graph algorithms and information retrieval"),
    ("medium_resolved", "A deterministic local memory system classifies documents, stores fingerprints, and retrieves related evidence with graph centrality and matrix scoring."),
    ("long_mixed", Array(repeating: "The memory substrate combines deterministic classification, bitmap filtering, semantic ranking, graph traversal, temporal scoring, and durable audit records.", count: 10).joined(separator: " ")),
    ("unresolved", "florble quux zibble wump snarkle"),
    ("code", "fn hamming(a: u64, b: u64) -> u32 { (a ^ b).count_ones() }")
]
