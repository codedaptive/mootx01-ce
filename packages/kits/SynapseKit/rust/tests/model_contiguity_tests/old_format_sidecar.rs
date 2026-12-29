// codechi:test zit
//! An old-format sidecar is rebuilt from the table on open.

use super::*;

/// A sidecar written in the earlier layout (format 0x0003, models interleaved
/// in key order) is stale by its version alone. The store rebuilds it from the
/// table on open, with no upgrade step, and the next open accepts the rebuilt
/// file.
#[test]
fn old_format_sidecar_is_rebuilt_from_the_table_on_open() {
    let scratch = scratch_dir();
    let storage = sqlite_storage(&scratch.path().join("contiguity.db"));
    let sidecar = sidecar_path(scratch.path());
    let items = 30usize;

    {
        let store = VectorStore::new(Arc::clone(&storage), Some(sidecar.clone()));
        store.add_payloads(&interleaved_inputs(0..items)).expect("add batch");
        store.find_nearest(&engram(0), MODELS[0], 1).expect("query");
        store.flush().expect("flush");
    }

    // The version field is the two bytes after the 4-byte magic.
    let mut bytes = std::fs::read(&sidecar).expect("read sidecar");
    assert_eq!(
        &bytes[4..6],
        &synapsekit::engine::resident_store::VEC_VERSION.to_le_bytes(),
        "the file carries the current format version"
    );
    bytes[4..6].copy_from_slice(&0x0003_u16.to_le_bytes());
    std::fs::write(&sidecar, &bytes).expect("write the old-format sidecar");

    {
        let store = VectorStore::new(Arc::clone(&storage), Some(sidecar.clone()));
        let hits = store.find_nearest(&engram(0), MODELS[0], 3).expect("query");
        assert_eq!(hits.len(), 3, "the rebuilt index serves the table's rows");
        assert_eq!(store.sidecar_rebuild_count(), 1, "the old-format sidecar was rebuilt once");
        let snap = store.resident_snapshot_for_testing();
        assert_eq!(snap.count, items * MODELS.len());
        for model in MODELS {
            assert_eq!(snap.model_scan_slot_count(model), items);
            assert!(scan_visits_only(&snap, model));
        }
    }

    let store = VectorStore::new(Arc::clone(&storage), Some(sidecar.clone()));
    store.find_nearest(&engram(0), MODELS[0], 3).expect("query");
    assert_eq!(store.sidecar_rebuild_count(), 0, "the rebuilt sidecar is current");
}
