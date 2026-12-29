// codechi:test zit
//! HCF-4: endpoint identity after a missing compact index zero.

// ── Endpoint identity after a missing compact index 0 ───────────────────

/// endpoint identity after a missing compact index 0. Each surviving node's
/// neighbours must resolve, through the emitted compact-index map, to the same items
/// as before the delete.
///
/// Fixture: nodeIdx=0 ("deleted-a") is absent from node_bytes; nodeIdx=1 ("live-b") and
/// nodeIdx=2 ("live-c") are live. `graph_rows()` re-compacts over live nodes only, so the
/// compact indices differ from the loaded ones; assertions go through the id map.
#[test]
fn hcf4_endpoint_identity_after_missing_compact_index_zero() {
    use synapsekit::engine::HNSWIndex;

    let mut idx = HNSWIndex::new(42);
    let model_id = "hcf4-model";

    // nodeIdx=0 absent from node_bytes — deleted from `vectors` before reload.
    // nodeIdx=1 ("live-b") and nodeIdx=2 ("live-c") are live 1-d float vectors.
    let mut node_bytes = std::collections::HashMap::new();
    node_bytes.insert(1i32, ("live-b".to_string(), vec![0x00u8, 0x00, 0x80, 0x3f]));  // 1.0f LE
    node_bytes.insert(2i32, ("live-c".to_string(), vec![0x00u8, 0x00, 0x00, 0x3f]));  // 0.5f LE

    let rows = vec![
        synapsekit::GraphRow {
            node_idx:        0,
            node_id:         "deleted-a".to_string(),
            layer:           0,
            generation:      0,
            // deleted-a had neighbours [1, 2] in compact space.
            neighbours_blob: vec![0x01, 0x00, 0x00, 0x00, 0x02, 0x00, 0x00, 0x00],
        },
        synapsekit::GraphRow {
            node_idx:        1,
            node_id:         "live-b".to_string(),
            layer:           0,
            generation:      0,
            // live-b had neighbour [2] in compact space → should resolve to "live-c".
            neighbours_blob: vec![0x02, 0x00, 0x00, 0x00],
        },
        synapsekit::GraphRow {
            node_idx:        2,
            node_id:         "live-c".to_string(),
            layer:           0,
            generation:      0,
            // live-c had neighbour [1] in compact space → should resolve to "live-b".
            neighbours_blob: vec![0x01, 0x00, 0x00, 0x00],
        },
    ];

    idx.load_from_graph_rows(&rows, &node_bytes, model_id, 0);

    assert!(
        idx.has_graph(),
        "graph must load with a tombstone placeholder at compact index 0"
    );

    // Build a compact-index → itemID map from graph_rows() output.
    // graph_rows() skips tombstoned nodes; live rows carry the compact nodeIdx
    // and the raw neighbours_blob in compact-index space.
    let emitted = idx.graph_rows();
    assert!(
        !emitted.is_empty(),
        "graph_rows() must emit at least one row for the live nodes"
    );

    let mut compact_to_id: std::collections::HashMap<i32, String> =
        std::collections::HashMap::new();
    for row in &emitted {
        compact_to_id.insert(row.node_idx, row.node_id.clone());
    }

    // Resolve each live node's neighbours through the compact map and assert
    // endpoint identity: the resolved itemID must be the correct OTHER node.
    for row in &emitted {
        let neighbours: Vec<i32> = row.decode_neighbours();
        for &neighbour_compact in &neighbours {
            if let Some(resolved_id) = compact_to_id.get(&neighbour_compact) {
                assert_ne!(
                    *resolved_id, row.node_id,
                    "endpoint identity: node '{}' has a \
                     neighbour that resolves to itself (compact index {} → '{}'); \
                     this indicates compact index mis-wiring. The graph must never \
                     produce self-referential neighbours.",
                    row.node_id, neighbour_compact, resolved_id
                );
                assert_ne!(
                    *resolved_id, "deleted-a",
                    "node '{}' has a neighbour that resolves to the deleted \
                     node 'deleted-a' (compact index {}); placeholder tombstone \
                     must not be reachable as a live endpoint.",
                    row.node_id, neighbour_compact
                );
            }
        }
    }

    // Verify the specific expected endpoint identities for this fixture.
    // graph_rows() remaps internal positions to compact live-only indices (0,1,...).
    // After the tombstone placeholder at internal pos 0, live-b is at internal pos 1
    // and live-c at internal pos 2. graph_rows() maps them to compact 0 and 1.
    // live-b's neighbour was live-c (internal pos 2 → compact 1 in graph_rows space).
    // live-c's neighbour was live-b (internal pos 1 → compact 0 in graph_rows space).
    // We verify via the id map, not by hardcoding the remapped compact indices.

    let live_b_row = emitted.iter().find(|r| r.node_id == "live-b")
        .expect("live-b must be in graph_rows()");
    let live_b_neighbour_ids: Vec<&str> = live_b_row.decode_neighbours()
        .iter()
        .filter_map(|ci| compact_to_id.get(ci).map(|s| s.as_str()))
        .collect();
    assert_eq!(
        live_b_neighbour_ids, vec!["live-c"],
        "endpoint identity: live-b's neighbour must resolve \
         to 'live-c'. Got: {:?}. Shifted compact indices would make live-b \
         point at the wrong node or itself.",
        live_b_neighbour_ids
    );

    let live_c_row = emitted.iter().find(|r| r.node_id == "live-c")
        .expect("live-c must be in graph_rows()");
    let live_c_neighbour_ids: Vec<&str> = live_c_row.decode_neighbours()
        .iter()
        .filter_map(|ci| compact_to_id.get(ci).map(|s| s.as_str()))
        .collect();
    assert_eq!(
        live_c_neighbour_ids, vec!["live-b"],
        "endpoint identity: live-c's neighbour must resolve \
         to 'live-b'. Got: {:?}. Shifted compact indices would make live-c \
         point at the wrong node or itself.",
        live_c_neighbour_ids
    );
}
