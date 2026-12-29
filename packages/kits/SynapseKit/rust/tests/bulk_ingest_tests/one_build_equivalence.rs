// codechi:test rit
//! A sidecarless bulk import builds once; deferred sidecar windows equal one build.

use super::*;

// ── (b) Sidecar-less bulk: build once, correct ───────────────────────────────

#[test]
fn sidecarless_bulk_import_builds_once_and_is_correct() {
    let storage: Arc<dyn Storage> = Arc::new(InMemoryStorage::with_estate(Uuid::new_v4()));
    open_schema(&storage);
    // Low threshold so the batch promotes to MIH; both indexes must still
    // agree (conformance gate) and find_nearest stays exact.
    let store = VectorStore::new_with_threshold(
        storage,
        None,
        100,
        synapsekit::engine::mih::MIHBandCount::M16,
    );

    let n = 300usize;
    let batch: Vec<VectorPayloadInput> = (0..n).map(binary_input).collect();
    store.add_payloads(&batch).expect("add_payloads");

    for i in (0..n).step_by(37) {
        let m = store.find_nearest(&engram(i), "minilm", 1).expect("find");
        assert_eq!(m.first().map(|x| x.item_id.as_str()), Some(format!("chunk-{i}").as_str()));
        assert_eq!(m.first().map(|x| x.distance), Some(0));
    }
    assert_eq!(store.sidecar_write_count(), 0, "no sidecar → no writes");
}

/// The span-encode duty's shape: many deferred windows over a sidecar-backed
/// store, each a small batch with some replacements. Each window costs ONE
/// sidecar write, and the array, its partition table and both indexes at the
/// end equal one build from the same final records: the in-place append and
/// the incremental partition and index maintenance change nothing but the
/// cost.
#[test]
fn sidecar_deferred_windows_equal_one_build() {
    let scratch = scratch_dir();
    let db = tmp_db(scratch.path());
    let side = tmp_vec(scratch.path());
    let storage = sqlite_storage(&db.to_string_lossy());
    open_schema(&storage);
    let store = VectorStore::new(storage, Some(side.clone()));

    let windows = 6usize;
    let size = 40usize;
    let mut final_ids: std::collections::BTreeSet<usize> = std::collections::BTreeSet::new();
    for w in 0..windows {
        let base = w * size;
        let mut ids: Vec<usize> = (base..base + size).collect();
        if w >= 2 {
            ids.extend((base - size)..(base - size + 10));
        }
        let batch: Vec<VectorPayloadInput> = ids.iter().map(|&i| binary_input(i)).collect();
        let before = store.sidecar_write_count();
        store.begin_deferred_index().expect("begin");
        store.add_payloads(&batch[..size / 2]).expect("add first half");
        store.add_payloads(&batch[size / 2..]).expect("add second half");
        store.publish_resident_index().expect("publish");
        let after = store.sidecar_write_count();
        assert_eq!(after - before, 1, "window {w}: sidecar writes");
        final_ids.extend(ids);
    }

    let db2 = tmp_db(scratch.path());
    let side2 = tmp_vec(scratch.path());
    let storage2 = sqlite_storage(&db2.to_string_lossy());
    open_schema(&storage2);
    let reference = VectorStore::new(storage2, Some(side2.clone()));
    let all: Vec<VectorPayloadInput> = final_ids.iter().map(|&i| binary_input(i)).collect();
    reference.add_payloads(&all).expect("reference build");

    let snap = store.resident_snapshot_for_testing();
    assert_eq!(
        snap.model_partitions,
        synapsekit::engine::resident::ResidentVectorArray::build_partitions(&snap.keys)
    );
    assert_eq!(snap.live_count(), final_ids.len());

    for i in (0..windows * size).step_by(3) {
        let a: Vec<(String, i32)> = store.find_nearest(&engram(i), "minilm", 3).expect("find")
            .into_iter().map(|m| (m.item_id, m.distance)).collect();
        let b: Vec<(String, i32)> = reference.find_nearest(&engram(i), "minilm", 3).expect("find")
            .into_iter().map(|m| (m.item_id, m.distance)).collect();
        assert_eq!(a, b, "probe {i}");
    }
}
