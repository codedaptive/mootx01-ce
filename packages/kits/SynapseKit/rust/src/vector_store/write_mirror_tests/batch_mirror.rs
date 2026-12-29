// codechi:test zit
//! Write-mirror tests: batch writes reaching the resident lanes.

use super::*;

#[test]
fn batch_float_rows_reach_resident_lanes() {
    let (_scratch, store, _) = seed_graph();
    let builds = store.hnsw_build_count_for(MODEL);
    let rows_before = store.hnsw_graph_row_count(MODEL).unwrap();
    let mut a = input(VectorPayload::from_f32(&vector_a()));
    a.item_id = "new-a".into();
    let mut b = input(VectorPayload::from_f32(&vector_b()));
    b.item_id = "new-b".into();
    store.add_payloads(&[a, b]).unwrap();
    assert!(store.hnsw_index_resident(MODEL), "batch must retain the resident graph");
    assert!(store.float_index_resident(MODEL));
    assert_eq!(store.hnsw_resident_node_counts(MODEL).unwrap().1, COUNT + 2);
    assert_eq!(live_float_count(&store), Some((COUNT + 2) as u32));
    assert_eq!(store.hnsw_build_count_for(MODEL), builds);
    store.flush().unwrap();
    assert!(store.hnsw_graph_row_count(MODEL).unwrap() > rows_before, "flush persists the grown graph");
    for (id, vector) in [("new-a", vector_a()), ("new-b", vector_b())] {
        for metric in [FloatMetric::Cosine, FloatMetric::L2] {
            let hits = store.find_nearest_float(&vector, MODEL, COUNT + 2, metric).unwrap();
            assert!(hits.iter().any(|h| h.item_id == id && h.distance == 0));
        }
    }
}

#[test]
fn batch_change_of_kind_drops_float_lane() {
    for (float_last, expected_resident) in [(false, false), (true, true)] {
        let (_scratch, store, _) = seed_graph();
        let binary = input(VectorPayload::from_engram(&engram(3)));
        let batch = if float_last { vec![binary, input(VectorPayload::from_f32(&vector_b()))] } else { vec![binary] };
        store.add_payloads(&batch).unwrap();
        assert_eq!(store.hnsw_index_resident(MODEL), expected_resident, "float_last={float_last}");
        assert_eq!(store.float_index_resident(MODEL), expected_resident, "float_last={float_last}");
        if float_last {
            assert_serves_b(&store, FloatMetric::Cosine, "last float");
            assert_serves_b(&store, FloatMetric::L2, "last float");
        }
    }
}

#[test]
fn batch_mirror_applies_committed_row_under_interleaved_write() {
    let (_scratch, store, _) = seed_graph();
    let fired = Arc::new(std::sync::atomic::AtomicBool::new(false));
    let hook_fired = fired.clone();
    store.arm_write_mirror_interleave(WriteMirrorSite::Committed, move |s| {
        hook_fired.store(true, std::sync::atomic::Ordering::SeqCst);
        s.add_payload(KEY, 0, &VectorPayload::from_f32(&vector_b()), MODEL, "1", FILED_AT).unwrap();
    });
    store.add_payloads(&[input(VectorPayload::from_f32(&vector_a()))]).unwrap();
    assert!(fired.load(std::sync::atomic::Ordering::SeqCst), "batch must reach the committed mirror seam");
    assert!(store.hnsw_index_resident(MODEL));
    assert_eq!(store.hnsw_resident_node_counts(MODEL).unwrap().1, COUNT);
    assert_eq!(store.float_index_live_slot_count(KEY, 0, MODEL), Some(1));
    assert_eq!(live_float_count(&store), Some(COUNT as u32));
    assert_serves_b(&store, FloatMetric::Cosine, "batch graph");
    assert_serves_b(&store, FloatMetric::L2, "batch exact");
}

#[test]
fn rows_with_a_non_integer_generation_are_skipped_by_the_batch_mirror() {
    let (_scratch, store, _) = seed_graph();
    let mut batch = input(VectorPayload::from_f32(&vector_a()));
    batch.item_id = "batch-row".into();
    store.arm_write_mirror_interleave(WriteMirrorSite::Committed, |s| {
        s.add_payload(KEY, 0, &VectorPayload::from_f32(&vector_b()), MODEL, "1", FILED_AT).unwrap();
        s.storage.row_store().insert("vectors", BTreeMap::from([
            ("id".into(), TypedValue::Uuid(Uuid::new_v4())),
            ("item_id".into(), TypedValue::Text("batch-row".into())),
            ("vector_index".into(), TypedValue::Int(0)),
            ("model_id".into(), TypedValue::Text(MODEL.into())),
            ("model_version".into(), TypedValue::Text("1".into())),
            ("kind".into(), TypedValue::Int(1)),
            ("dim".into(), TypedValue::Int(8)),
            ("payload".into(), TypedValue::Blob(VectorPayload::from_f32(&vector_b()).bytes)),
            ("scale".into(), TypedValue::Null),
            ("filed_at".into(), TypedValue::Timestamp(FILED_AT)),
            ("generation".into(), TypedValue::Text("not an integer".into())),
        ])).unwrap();
    });
    assert!(store.add_payloads(&[batch]).is_ok());
    for metric in [FloatMetric::Cosine, FloatMetric::L2] {
        let hits = store.find_nearest_float(&vector_a(), MODEL, COUNT + 1, metric).unwrap();
        assert!(hits.iter().any(|hit| hit.item_id == "batch-row" && hit.distance == 0));
    }
}

#[test]
fn batch_replaced_vector_supersedes_old_node() {
    let (_scratch, store, vectors) = seed_graph();
    let mut second = input(VectorPayload::from_f32(&vector_a()));
    second.item_id = "item-4".into();
    let mut last = input(VectorPayload::from_f32(&vector_b()));
    last.item_id = "item-4".into();
    store.add_payloads(&[input(VectorPayload::from_f32(&vector_b())), second, last]).unwrap();
    assert_eq!(store.hnsw_resident_node_counts(MODEL).map(|counts| counts.1), Some(COUNT));
    assert_eq!(live_float_count(&store), Some(COUNT as u32));
    for id in [KEY, "item-4"] {
        assert_eq!(store.float_index_live_slot_count(id, 0, MODEL), Some(1));
        assert_eq!(store.get_payload(id, 0, MODEL).unwrap().unwrap().bytes, VectorPayload::from_f32(&vector_b()).bytes);
        for metric in [FloatMetric::Cosine, FloatMetric::L2] {
            let hits = store.find_nearest_float(&vector_b(), MODEL, COUNT, metric).unwrap();
            assert!(hits.iter().any(|h| h.item_id == id && h.distance == 0));
            let hits = store.find_nearest_float(&vectors[id], MODEL, COUNT, metric).unwrap();
            assert!(!hits.iter().any(|h| h.item_id == id && h.distance == 0));
        }
    }
}
