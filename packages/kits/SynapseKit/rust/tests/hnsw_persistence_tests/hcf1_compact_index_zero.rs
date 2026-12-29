// codechi:test zit
//! HCF-1: a tombstone at compact index zero does not suppress search.

// ── tombstone at compact index 0 does not suppress search ─────────────

/// a graph whose compact index 0 is a tombstone placeholder still loads, and
/// search returns the live nodes. The endpoint-identity test pins the same shape.
#[test]
fn hcf1_tombstone_at_compact_index_zero_does_not_suppress_search() {
    use synapsekit::engine::HNSWIndex;

    let mut idx = HNSWIndex::new(42);
    let model_id = "hcf1-model";

    // nodeIdx=0 absent from node_bytes — deleted from `vectors` before reload.
    // nodeIdx=1 and nodeIdx=2 are live 1-dimensional float vectors.
    let mut node_bytes = std::collections::HashMap::new();
    node_bytes.insert(1i32, ("live-b".to_string(), vec![0x00u8, 0x00, 0x80, 0x3f]));  // 1.0f LE
    node_bytes.insert(2i32, ("live-c".to_string(), vec![0x00u8, 0x00, 0x00, 0x3f]));  // 0.5f LE

    let rows = vec![
        synapsekit::GraphRow {
            node_idx:        0,
            node_id:         "deleted-a".to_string(),
            layer:           0,
            // Neighbours: [1, 2] in old nodeIdx space (LE i32).
            generation: 0, neighbours_blob: vec![0x01, 0x00, 0x00, 0x00, 0x02, 0x00, 0x00, 0x00],
        },
        synapsekit::GraphRow {
            node_idx:        1,
            node_id:         "live-b".to_string(),
            layer:           0,
            generation: 0, neighbours_blob: vec![0x00, 0x00, 0x00, 0x00],  // neighbour: nodeIdx=0
        },
        synapsekit::GraphRow {
            node_idx:        2,
            node_id:         "live-c".to_string(),
            layer:           0,
            generation: 0, neighbours_blob: vec![0x00, 0x00, 0x00, 0x00],
        },
    ];

    idx.load_from_graph_rows(&rows, &node_bytes, model_id, 0);

    assert!(
        idx.has_graph(),
        "graph must load with a tombstone placeholder at compact index 0"
    );

    // The stride comes from the node_bytes map, not the nodes Vec.
    // Search must return live nodes regardless of tombstone at index 0.
    let results = idx.search(&[1.0_f32], model_id, 5).expect("search must not fail");
    assert!(
        !results.is_empty(),
        "search must return live nodes when compact index 0 \
         is a tombstone placeholder. Skipping the missing node would mis-wire neighbour edges."
    );
    assert!(
        !results.iter().any(|m| m.item_id == "deleted-a"),
        "the tombstone placeholder must not appear in search results"
    );
}
