// codechi:test rit
//! Reclaim and the whole-record vacuum remove only the rows they own.

use super::*;

#[test]
fn reclaim_removes_retired_and_non_serving_rows_only() {
    let (store, raw) = make_store();
    let f = |v: &[f32]| VectorPayload::from_f32(v);
    store.add_payload("i1", 0, &f(&[1.0, 0.0]), "live-v1", "1", NOW).unwrap();
    store.add_payload("i2", 0, &f(&[0.0, 1.0]), "live-v1", "1", NOW).unwrap();
    store.add_payload("i1", 0, &f(&[1.0, 0.0]), "lsa-v1", "1", NOW).unwrap();
    store.add_payload("i2", 0, &f(&[0.0, 1.0]), "fdc-v1", "1", NOW).unwrap();
    // A non-serving generation row for the live model, written raw
    // (generation 7 while the model serves generation 0).
    let mut values = BTreeMap::new();
    values.insert("id".to_string(), TypedValue::Uuid(Uuid::new_v4()));
    values.insert("item_id".to_string(), TypedValue::Text("i3".into()));
    values.insert("vector_index".to_string(), TypedValue::Int(0));
    values.insert("model_id".to_string(), TypedValue::Text("live-v1".into()));
    values.insert("model_version".to_string(), TypedValue::Text("1".into()));
    values.insert("kind".to_string(), TypedValue::Int(1));
    values.insert("dim".to_string(), TypedValue::Int(2));
    values.insert("payload".to_string(), TypedValue::Blob(f(&[1.0, 1.0]).bytes));
    values.insert("scale".to_string(), TypedValue::Null);
    values.insert("filed_at".to_string(), TypedValue::Timestamp(NOW));
    values.insert("generation".to_string(), TypedValue::Int(7));
    raw.row_store().insert("vectors", values).unwrap();

    let (retired, non_serving) = store
        .reclaim_retired_vector_rows(&["lsa-v1", "nmf-v1", "ppmi-v1", "fdc-v1"])
        .unwrap();
    assert_eq!(retired, 2);
    assert_eq!(non_serving, 1);
    let remaining = raw
        .row_store()
        .query_projected("vectors", &["model_id", "generation"], Some(&StoragePredicate::IsTrue), &[], None, None)
        .unwrap();
    assert_eq!(remaining.len(), 2);
    for row in &remaining {
        assert_eq!(row.get("model_id"), Some(&TypedValue::Text("live-v1".into())));
        assert_eq!(row.get("generation"), Some(&TypedValue::Int(0)));
    }
}

#[test]
fn whole_record_vacuum_removes_float_and_graph_rows_keeps_binary_and_span_rows() {
    use engram_lib::Engram;
    use synapsekit::engine::payload::VectorKind;
    let (store, raw) = make_store();
    // Binary rows (kind 0) at lane 0 and float rows (kind 1) at lane 1 for two
    // models; span rows (kind 2) under the encoder model.
    let binary = VectorPayload { kind: VectorKind::Binary, dim: 256, bytes: vec![0x0F; 32], scale: None };
    for model in ["live-v1", "other-v1"] {
        store.add_payload("i1", 0, &binary, model, "1", NOW).unwrap();
        store.add_payload("i1", 1, &VectorPayload::from_f32(&[1.0, 0.0]), model, "1", NOW).unwrap();
    }
    store
        .write_span_vectors("i1", "arctic-embed-s-w60", "1", &[span(0, vec![1, 2], 1.0, 0, 30)], NOW)
        .unwrap();
    store.flush().unwrap();
    let mut graph = BTreeMap::new();
    graph.insert("model_id".to_string(), TypedValue::Text("live-v1".into()));
    graph.insert("node_idx".to_string(), TypedValue::Int(0));
    graph.insert("node_id".to_string(), TypedValue::Text("i1".into()));
    graph.insert("layer".to_string(), TypedValue::Int(0));
    graph.insert("neighbours".to_string(), TypedValue::Blob(vec![0, 0, 0, 0]));
    graph.insert("generation".to_string(), TypedValue::Int(0));
    raw.row_store().insert("hnsw_graph", graph).unwrap();

    let (float_rows, graph_rows) = store.reclaim_whole_record_float_rows().unwrap();
    assert_eq!((float_rows, graph_rows), (2, 1));
    let mut kinds: Vec<i64> = raw
        .row_store()
        .query_projected("vectors", &["kind"], Some(&StoragePredicate::IsTrue), &[], None, None)
        .unwrap()
        .iter()
        .map(|row| match row.get("kind") { Some(TypedValue::Int(k)) => *k, _ => -1 })
        .collect();
    kinds.sort();
    assert_eq!(kinds, vec![0, 0, 2]);
    assert_eq!(raw.row_store().count("hnsw_graph", None).unwrap(), 0);
    // A second pass finds nothing and the binary lane still serves.
    assert_eq!(store.reclaim_whole_record_float_rows().unwrap(), (0, 0));
    let probe = Engram::new(0x0F0F_0F0F_0F0F_0F0F, 0x0F0F_0F0F_0F0F_0F0F, 0x0F0F_0F0F_0F0F_0F0F, 0x0F0F_0F0F_0F0F_0F0F);
    let ids: Vec<String> = store.find_nearest(&probe, "live-v1", 5).unwrap().into_iter().map(|m| m.item_id).collect();
    assert_eq!(ids, vec!["i1".to_string()]);
}
