// codechi:test rit
//! A single-add loop equals one build; a memory-only deferred window merges every
//! pass once.

use super::*;

/// The encoder's shape: one `add_vector` per drawer, hundreds of times,
/// over a sidecar-backed store, with some replacements. The array, its
/// partition table and both indexes at the end equal one build from the same
/// final records.
#[test]
fn single_add_loop_equals_one_build() {
    let scratch = scratch_dir();
    let db = tmp_db(scratch.path());
    let side = tmp_vec(scratch.path());
    let storage = sqlite_storage(&db.to_string_lossy());
    open_schema(&storage);
    let store = VectorStore::new(storage, Some(side.clone()));
    let n = 200usize;
    for i in 0..n {
        store.add_vector(&format!("chunk-{i}"), &engram(i), "minilm", "1.0.0", FILED_AT).expect("add");
        if i % 5 == 4 {
            let j = i - 3;
            store.add_vector(&format!("chunk-{j}"), &engram(j), "minilm", "1.0.0", FILED_AT).expect("re-add");
        }
    }
    store.flush().expect("flush");

    let db2 = tmp_db(scratch.path());
    let side2 = tmp_vec(scratch.path());
    let storage2 = sqlite_storage(&db2.to_string_lossy());
    open_schema(&storage2);
    let reference = VectorStore::new(storage2, Some(side2.clone()));
    let all: Vec<VectorPayloadInput> = (0..n).map(binary_input).collect();
    reference.add_payloads(&all).expect("reference build");

    let snap = store.resident_snapshot_for_testing();
    assert_eq!(
        snap.model_partitions,
        synapsekit::engine::resident::ResidentVectorArray::build_partitions(&snap.keys)
    );
    assert_eq!(snap.live_count(), n);
    for i in (0..n).step_by(11) {
        let a: Vec<(String, i32)> = store.find_nearest(&engram(i), "minilm", 3).expect("find")
            .into_iter().map(|m| (m.item_id, m.distance)).collect();
        let b: Vec<(String, i32)> = reference.find_nearest(&engram(i), "minilm", 3).expect("find")
            .into_iter().map(|m| (m.item_id, m.distance)).collect();
        assert_eq!(a, b, "probe {i}");
    }
}

// Memory-only deferred-index window (no sidecar): begin → several add_payloads
// (one per simulated drain pass) → publish rebuilds the index once and recovers every vector.
#[test]
fn memory_only_deferred_window_merges_all_passes_once() {
    let storage: Arc<dyn Storage> = Arc::new(InMemoryStorage::with_estate(Uuid::new_v4()));
    open_schema(&storage);
    let store = VectorStore::new_with_threshold(
        storage,
        None,
        100,
        synapsekit::engine::mih::MIHBandCount::M16,
    );

    let n = 300usize;
    store.begin_deferred_index().expect("begin");
    // Three "drain passes" worth of writes inside one deferred window.
    let p1: Vec<VectorPayloadInput> = (0..100).map(binary_input).collect();
    let p2: Vec<VectorPayloadInput> = (100..200).map(binary_input).collect();
    let p3: Vec<VectorPayloadInput> = (200..n).map(binary_input).collect();
    store.add_payloads(&p1).expect("add p1");
    store.add_payloads(&p2).expect("add p2");
    store.add_payloads(&p3).expect("add p3");
    store.publish_resident_index().expect("publish");

    for i in (0..n).step_by(37) {
        let m = store.find_nearest(&engram(i), "minilm", 1).expect("find");
        assert_eq!(m.first().map(|x| x.item_id.as_str()), Some(format!("chunk-{i}").as_str()));
        assert_eq!(m.first().map(|x| x.distance), Some(0));
    }
}
