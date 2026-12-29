// codechi:test zit

use super::*;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

#[test]
fn foreign_commit_in_add_payloads_window_serves_committed_row() {
    const FOREIGN: [f32; 8] = [1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0];
    const BATCH: [f32; 8] = [0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0];
    let (_scratch, store, _) = seed_graph();
    let fired = Arc::new(AtomicBool::new(false));
    let hook_fired = fired.clone();
    store.arm_write_mirror_interleave(WriteMirrorSite::Committed, move |s| {
        let foreign_id = Uuid::new_v4();
        s.storage.row_store().upsert("vectors", BTreeMap::from([
            ("id".into(), TypedValue::Uuid(foreign_id)),
            ("item_id".into(), TypedValue::Text(KEY.into())),
            ("vector_index".into(), TypedValue::Int(0)),
            ("model_id".into(), TypedValue::Text(MODEL.into())),
            ("model_version".into(), TypedValue::Text("1".into())),
            ("kind".into(), TypedValue::Int(1)),
            ("dim".into(), TypedValue::Int(8)),
            ("payload".into(), TypedValue::Blob(VectorPayload::from_f32(&FOREIGN).bytes)),
            ("scale".into(), TypedValue::Null),
            ("filed_at".into(), TypedValue::Timestamp(FILED_AT)),
            ("generation".into(), TypedValue::Int(0)),
        ]), &["item_id".into(), "vector_index".into(), "model_id".into(), "generation".into()]).unwrap();
        let deadline = Instant::now() + Duration::from_secs(10);
        loop {
            if s.state.lock().unwrap().commit_inbox.iter().any(|change| change.row_key == Some(foreign_id)) {
                break;
            }
            assert!(Instant::now() < deadline, "foreign commit did not reach the observer inbox");
            std::thread::yield_now();
        }
        hook_fired.store(true, Ordering::SeqCst);
    });
    store.add_payloads(&[input(VectorPayload::from_f32(&BATCH))]).unwrap();
    assert!(fired.load(Ordering::SeqCst), "committed hook did not fire");
    for metric in [FloatMetric::Cosine, FloatMetric::L2] {
        let foreign_hits = store.find_nearest_float(&FOREIGN, MODEL, COUNT, metric).unwrap();
        assert!(foreign_hits.iter().any(|hit| hit.item_id == KEY && hit.distance == 0), "foreign vector, {metric:?}");
        assert_eq!(foreign_hits.iter().filter(|hit| hit.item_id == KEY).count(), 1, "foreign key, {metric:?}");
        let batch_hits = store.find_nearest_float(&BATCH, MODEL, COUNT, metric).unwrap();
        assert!(!batch_hits.iter().any(|hit| hit.item_id == KEY && hit.distance == 0), "batch vector, {metric:?}");
    }
    assert_eq!(store.hnsw_resident_node_counts(MODEL).unwrap().1, COUNT);
    assert_eq!(store.float_index_live_slot_count(KEY, 0, MODEL), Some(1));
    assert_eq!(store.get_payload(KEY, 0, MODEL).unwrap().unwrap().bytes, vec![
        0, 0, 128, 63, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    ]);
}
