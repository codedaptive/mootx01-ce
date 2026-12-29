// codechi:test zit
//! A huge layer and a negative node index are rejected.

// ── layer > HNSW_MAX_PERSISTED_LAYER rejects whole graph ──────────────

/// a row with `layer = HNSW_MAX_PERSISTED_LAYER + 1`
/// must cause the whole graph to be rejected. `has_graph()` must be false.
///
/// Phase 0 of `load_from_graph_rows` rejects the row.
#[test]
fn huge_layer_rejected() {
    use synapsekit::engine::HNSWIndex;
    use synapsekit::engine::hnsw_index::HNSW_MAX_PERSISTED_LAYER;

    let mut idx = HNSWIndex::new(42);
    let model_id = "hcc1-model";

    let bad_row = synapsekit::GraphRow {
        node_idx:        0,
        node_id:         "x".to_string(),
        layer:           HNSW_MAX_PERSISTED_LAYER + 1,  // 33 — one above the cap
        // generation 0 = pre-shadow-swap serving generation. Engine-level fixtures
        // are generation-agnostic; 0 is accepted by any generation filter.
        generation: 0,
        neighbours_blob: Vec::new(),
    };

    let mut node_bytes = std::collections::HashMap::new();
    node_bytes.insert(0i32, ("x".to_string(), vec![0u8, 0, 0x80, 0x3f]));

    let rows = vec![bad_row];
    idx.load_from_graph_rows(&rows, &node_bytes, model_id, 0);

    assert!(
        !idx.has_graph(),
        "row with layer={} (> max {}) must reject whole graph; \
         has_graph() must be false.",
        HNSW_MAX_PERSISTED_LAYER + 1, HNSW_MAX_PERSISTED_LAYER
    );
}

// ── negative node_idx rejects whole graph ────────────────────────────

/// a row with `node_idx = -1` placed alongside valid rows 0 and 1 must cause
/// `load_from_graph_rows` to reject the WHOLE graph; `has_graph()` must be false.
///
/// Phase 0 checks `node_idx < 0` on every row before any state is built. The valid rows
/// are part of the fixture: without them the empty-bytes guard would reject the graph
/// for an unrelated reason.
#[test]
fn negative_node_idx_rejected() {
    use synapsekit::engine::HNSWIndex;

    let mut idx = HNSWIndex::new(42);
    let model_id = "hcc2-model";

    // Row with invalid node_idx=-1 alongside two valid live rows.
    let rows = vec![
        synapsekit::GraphRow {
            node_idx:        -1,
            node_id:         "bad".to_string(),
            layer:           0,
            generation:      0,
            neighbours_blob: Vec::new(),
        },
        synapsekit::GraphRow {
            node_idx:        0,
            node_id:         "p".to_string(),
            layer:           0,
            generation:      0,
            neighbours_blob: vec![0x01, 0x00, 0x00, 0x00],
        },
        synapsekit::GraphRow {
            node_idx:        1,
            node_id:         "q".to_string(),
            layer:           0,
            generation:      0,
            neighbours_blob: vec![0x00, 0x00, 0x00, 0x00],
        },
    ];

    let mut node_bytes = std::collections::HashMap::new();
    // Valid float bytes for nodes 0 and 1 (1.0 and 0.5 as LE f32).
    node_bytes.insert(0i32, ("p".to_string(), vec![0x00u8, 0x00, 0x80, 0x3f]));
    node_bytes.insert(1i32, ("q".to_string(), vec![0x00u8, 0x00, 0x00, 0x3f]));

    idx.load_from_graph_rows(&rows, &node_bytes, model_id, 0);

    assert!(
        !idx.has_graph(),
        "row with node_idx=-1 alongside valid \
         rows must reject the whole graph; has_graph() must be false. Pre-fix code \
         processes the -1 row as a tombstone and loads the live rows, leaving \
         has_graph()=true."
    );
}
