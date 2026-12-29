// codechi:test rit
//! A reconciled load is deterministic and persists the grown topology on flush.

use super::*;

/// Identical table rows and starting topology yield byte-identical grown rows.
#[test]
fn reconciled_load_is_deterministic() {
    use persistence_kit::{Column, StoragePredicate, TypedValue};

    let (_scratch, db_path) = scratch_db("vk_membership_deterministic");
    let storage = make_sqlite_storage(&db_path);
    let mut batch = membership_batch();
    // Byte-identical vectors exercise the key backstop as well as the hash order.
    batch.push(VectorPayloadInput {
        item_id: "batch-collision".to_string(),
        vector_index: 0,
        payload: batch[0].payload.clone(),
        model_id: MODEL_ID.to_string(),
        model_version: "1".to_string(),
        filed_at_ms: FILED_AT,
    });
    let original_rows;
    let first_rows;
    {
        let store = VectorStore::open_with_hnsw_threshold(storage.clone(), HNSW_THRESHOLD)
            .expect("open first store");
        persist_membership_fixture(&store);
        original_rows = persisted_membership_rows(&storage);
        // Evicted, so the batch leaves its rows for the next load to reconcile.
        store.evict_float_indices();
        store.add_payloads(&batch).expect("write missing members");
        let probe = batch[0].payload.as_f32_vec().expect("probe");
        store.find_nearest_float(&probe, MODEL_ID, 1, FloatMetric::Cosine)
            .expect("first reconciled query");
        assert!(store.hnsw_index_resident(MODEL_ID));
        store.flush().expect("persist first reconciled graph");
        first_rows = persisted_membership_rows(&storage);
    }

    // Restore only the original topology; the float table remains identical.
    let rows = storage.row_store();
    rows.delete("hnsw_graph", &StoragePredicate::Eq(
        Column::new("hnsw_graph", "model_id"),
        TypedValue::Text(MODEL_ID.to_string()),
    )).expect("restore original topology: clear grown rows");
    for row in original_rows {
        rows.insert("hnsw_graph", row).expect("restore original topology row");
    }
    let second_rows;
    {
        let reopened = VectorStore::open_with_hnsw_threshold(storage.clone(), HNSW_THRESHOLD)
            .expect("open second store");
        let probe = batch[0].payload.as_f32_vec().expect("probe");
        reopened.find_nearest_float(&probe, MODEL_ID, 1, FloatMetric::Cosine)
            .expect("second reconciled query");
        assert!(reopened.hnsw_index_resident(MODEL_ID));
        assert_eq!(reopened.hnsw_build_count_for(MODEL_ID), 0);
        reopened.flush().expect("persist second reconciled graph");
        second_rows = persisted_membership_rows(&storage);
    }

    let layer_zero = |graph: &[std::collections::BTreeMap<String, TypedValue>]| {
        graph.iter()
            .filter(|row| row.get("layer") == Some(&TypedValue::Int(0)))
            .map(|row| match row.get("node_id") {
                Some(TypedValue::Text(item_id)) => item_id.clone(),
                other => panic!("node_id must be text, got {other:?}"),
            })
            .collect::<Vec<_>>()
    };
    let first_nodes = layer_zero(&first_rows);
    let second_nodes = layer_zero(&second_rows);
    assert_eq!(
        first_nodes.len(), N + batch.len(),
        "first reconciled topology must contain every table row, not an unchanged graph"
    );
    assert_eq!(second_nodes.len(), N + batch.len(), "second load must reconcile too");
    // Independent FNV-1a 64 oracle: standard offset basis and prime.
    let content_hash = |input: &VectorPayloadInput| {
        input.payload.bytes.iter().fold(0xcbf2_9ce4_8422_2325_u64, |hash, byte| {
            (hash ^ u64::from(*byte)).wrapping_mul(0x0000_0100_0000_01b3)
        })
    };
    let mut expected_order: Vec<_> = batch.iter().collect();
    expected_order.sort_by(|a, b| {
        content_hash(a).cmp(&content_hash(b)).then_with(|| a.item_id.cmp(&b.item_id))
    });
    let expected_ids: Vec<_> = expected_order.iter().map(|input| input.item_id.clone()).collect();
    assert_eq!(&first_nodes[N..], expected_ids.as_slice(), "missing rows use hash/key order");
    assert_eq!(first_rows, second_rows, "identical loads must persist identical topology rows");
}

/// Flush must persist new members, not merely leave them in the resident graph.
#[test]
fn reconciled_load_persists_grown_topology_on_flush() {
    use persistence_kit::TypedValue;

    let (_scratch, db_path) = scratch_db("vk_membership_flush");
    let batch = membership_batch();
    let original_row_count;
    {
        let store = open_store(&db_path);
        persist_membership_fixture(&store);
        original_row_count = store.hnsw_graph_row_count(MODEL_ID).expect("original row count");
        store.add_payloads(&batch).expect("write missing members");
        let probe = batch[0].payload.as_f32_vec().expect("probe");
        store.find_nearest_float(&probe, MODEL_ID, 1, FloatMetric::Cosine)
            .expect("reconciled query before flush");
        assert!(store.hnsw_index_resident(MODEL_ID));
        store.flush().expect("flush grown topology");
    }

    let storage = make_sqlite_storage(&db_path);
    let reopened = VectorStore::open_with_hnsw_threshold(storage.clone(), HNSW_THRESHOLD)
        .expect("reopen flushed store");
    assert!(!reopened.hnsw_index_resident(MODEL_ID));
    // Read before the first query: another reconciliation cannot mask a lost flush.
    assert!(
        reopened.hnsw_graph_row_count(MODEL_ID).expect("grown row count") > original_row_count,
        "flush must persist more graph rows after membership reconciliation"
    );
    let persisted = persisted_membership_rows(&storage);
    for input in &batch {
        assert!(
            persisted.iter().any(|row| {
                row.get("node_id") == Some(&TypedValue::Text(input.item_id.clone()))
                    && row.get("layer") == Some(&TypedValue::Int(0))
            }),
            "flushed topology must contain new node {} before any further query",
            input.item_id
        );
    }
    assert_membership_self_matches(&reopened, &batch);
    assert_eq!(reopened.hnsw_build_count_for(MODEL_ID), 0);
}
