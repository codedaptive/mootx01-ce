// codechi:test zit
//! HCF-2: an empty reload clears state; two loads then tombstoning all does not crash.

// ── empty reload clears state ─────────────────────────────────────────

/// an empty reload of a populated graph leaves `has_graph()=false`, so the
/// previous graph is cleared.
#[test]
fn hcf2b_empty_reload_clears_state() {
    use synapsekit::engine::HNSWIndex;

    let mut idx = HNSWIndex::new(42);
    let model_id = "hcf2b-model";

    // Step 1: load a valid 2-node graph.
    let mut node_bytes = std::collections::HashMap::new();
    node_bytes.insert(0i32, ("x".to_string(), vec![0x00u8, 0x00, 0x80, 0x3f]));
    node_bytes.insert(1i32, ("y".to_string(), vec![0x00u8, 0x00, 0x00, 0x3f]));

    let rows = vec![
        synapsekit::GraphRow { node_idx: 0, node_id: "x".to_string(), layer: 0,
                              generation: 0, neighbours_blob: vec![0x01, 0x00, 0x00, 0x00] },
        synapsekit::GraphRow { node_idx: 1, node_id: "y".to_string(), layer: 0,
                              generation: 0, neighbours_blob: vec![0x00, 0x00, 0x00, 0x00] },
    ];
    idx.load_from_graph_rows(&rows, &node_bytes, model_id, 0);
    assert!(idx.has_graph(), "setup: graph must be resident after valid load");

    // Step 2: reload with empty rows.
    // The reload clears all state before the empty-rows check.
    let empty: Vec<synapsekit::GraphRow> = vec![];
    let empty_bytes: std::collections::HashMap<i32, (String, Vec<u8>)> = std::collections::HashMap::new();
    idx.load_from_graph_rows(&empty, &empty_bytes, model_id, 0);

    assert!(
        !idx.has_graph(),
        "load_from_graph_rows(&[]) must reset all state; \
         has_graph() must be false after an empty reload on a previously-populated index."
    );
}

// ── two-load sequence then full tombstone — no crash ──────────────────

/// after loading a 3-node graph and then reloading with a 1-node graph,
/// tombstoning the remaining node must leave `has_graph()=false`.
#[test]
fn hcf2a_two_load_sequence_then_tombstone_all_no_crash() {
    use synapsekit::engine::HNSWIndex;

    let mut idx = HNSWIndex::new(42);
    let model_id = "hcf2a-model";

    // Step 1: load a 3-node graph.
    let mut bytes3 = std::collections::HashMap::new();
    bytes3.insert(0i32, ("a".to_string(), vec![0x00u8, 0x00, 0x80, 0x3f]));
    bytes3.insert(1i32, ("b".to_string(), vec![0x00u8, 0x00, 0x00, 0x3f]));
    bytes3.insert(2i32, ("c".to_string(), vec![0x00u8, 0x00, 0x80, 0x3e]));

    let rows3 = vec![
        synapsekit::GraphRow { node_idx: 0, node_id: "a".to_string(), layer: 0,
                              generation: 0, neighbours_blob: vec![0x01, 0x00, 0x00, 0x00] },
        synapsekit::GraphRow { node_idx: 1, node_id: "b".to_string(), layer: 0,
                              generation: 0, neighbours_blob: vec![0x00, 0x00, 0x00, 0x00] },
        synapsekit::GraphRow { node_idx: 2, node_id: "c".to_string(), layer: 0,
                              generation: 0, neighbours_blob: vec![0x00, 0x00, 0x00, 0x00] },
    ];
    idx.load_from_graph_rows(&rows3, &bytes3, model_id, 0);
    assert!(idx.has_graph(), "setup: 3-node graph must be resident");

    // Step 2: reload with a 1-node graph; the load resets state before processing.
    let mut bytes1 = std::collections::HashMap::new();
    bytes1.insert(0i32, ("x".to_string(), vec![0x00u8, 0x00, 0x80, 0x3f]));

    let rows1 = vec![
        synapsekit::GraphRow { node_idx: 0, node_id: "x".to_string(), layer: 0,
                              generation: 0, neighbours_blob: vec![] },
    ];
    idx.load_from_graph_rows(&rows1, &bytes1, model_id, 0);
    assert!(idx.has_graph(), "1-node graph must be resident after second load");

    // Step 3: tombstone the only live node. tombstone() calls repair_entry_point(),
    // which finds no live nodes and clears entry_point, so has_graph() is false.
    idx.tombstone("x");

    assert!(
        !idx.has_graph(),
        "\
         after tombstoning the only node, has_graph() must be false. Pre-fix \
         tombstone() skips repair_entry_point(), leaving entry_point set to \
         the now-dead node."
    );
}
