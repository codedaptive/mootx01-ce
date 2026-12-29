// codechi:test zit
//! Misaligned and oversized blobs are rejected.

// ── misaligned blob rejects whole graph ───────────────────────────────

/// a row whose `neighbours_blob` length is not divisible by 4 must reject the
/// whole graph.
///
/// Phase 0 checks `blob_len % 4 != 0` and rejects the graph.
#[test]
fn misaligned_blob_rejected() {
    use synapsekit::engine::HNSWIndex;

    let mut idx = HNSWIndex::new(42);
    let model_id = "hcc3-model";

    let bad_row = synapsekit::GraphRow {
        node_idx:        0,
        node_id:         "x".to_string(),
        layer:           0,
        generation: 0, neighbours_blob: vec![0, 0, 0, 0, 0xFF],  // 5 bytes — not divisible by 4
    };

    let mut node_bytes = std::collections::HashMap::new();
    node_bytes.insert(0i32, ("x".to_string(), vec![0u8, 0, 0x80, 0x3f]));
    let rows = vec![bad_row];
    idx.load_from_graph_rows(&rows, &node_bytes, model_id, 0);

    assert!(
        !idx.has_graph(),
        "5-byte blob (misaligned) must reject whole graph; has_graph() must be false."
    );
}

// ── oversized blob rejects whole graph ────────────────────────────────

/// a row whose `neighbours_blob` encodes more than `HNSW_M0` neighbours must
/// reject the whole graph.
///
/// Phase 0 checks `blob_len > HNSW_M0 * 4` and rejects the graph.
#[test]
fn oversized_blob_rejected() {
    use synapsekit::engine::HNSWIndex;
    use synapsekit::engine::hnsw_index::HNSW_M0;

    let mut idx = HNSWIndex::new(42);
    let model_id = "hcc4-model";

    // HNSW_M0 = 32 → max blob = 128 bytes. Use 132 bytes (33 Int32 entries).
    let oversized_blob = vec![0u8; (HNSW_M0 + 1) * 4];
    let bad_row = synapsekit::GraphRow {
        node_idx:        0,
        node_id:         "x".to_string(),
        layer:           0,
        generation: 0, neighbours_blob: oversized_blob,
    };

    let mut node_bytes = std::collections::HashMap::new();
    node_bytes.insert(0i32, ("x".to_string(), vec![0u8, 0, 0x80, 0x3f]));
    let rows = vec![bad_row];
    idx.load_from_graph_rows(&rows, &node_bytes, model_id, 0);

    assert!(
        !idx.has_graph(),
        "{}-byte blob (> {} max) must reject whole graph; has_graph() must be false.",
        (HNSW_M0 + 1) * 4, HNSW_M0 * 4
    );
}
