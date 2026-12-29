// codechi:test rit
//! A same-batch revision leaves one live slot, memory-only and with a sidecar; a
//! revision across calls keeps only the final.

use super::*;

/// Path: immediate memory-only write, one batch holding v1 then v2 of one
/// logical position. SPEC B-3e: the later revision replaces the earlier, so one
/// live slot remains.
#[test]
fn same_batch_revision_leaves_one_live_slot_memory_only() {
    let storage: Arc<dyn Storage> = Arc::new(InMemoryStorage::with_estate(Uuid::new_v4()));
    open_schema(&storage);
    let store = VectorStore::new_no_sidecar(storage);

    store
        .add_payloads(&[versioned_v1(), versioned_v2()])
        .expect("add v1 and v2 in one batch");

    assert_one_live_final_revision(&store);
}

/// Path: immediate sidecar-backed write, one batch holding v1 then v2 of one
/// logical position. A filler add runs first, so the batch under test is measured
/// alone: the batch is one bulk maintenance pass and costs one sidecar write. The
/// filler is `filler-0` at vector_index 0 in `filler-model` (Engram(1,0,0,0)), so
/// after the batch the resident array and the sidecar on disk each hold two live
/// slots: the target's one slot and the filler. The target slot holds v2.
#[test]
fn same_batch_revision_leaves_one_live_slot_with_sidecar() {
    let scratch = scratch_dir();
    let db = tmp_db(scratch.path());
    let side = tmp_vec(scratch.path());
    let storage = sqlite_storage(&db.to_string_lossy());
    open_schema(&storage);
    let store = VectorStore::new(storage, Some(side.clone()));

    store.add_payloads(&fillers(1)).expect("add filler");
    let writes_before = store.sidecar_write_count();
    store
        .add_payloads(&[versioned_v1(), versioned_v2()])
        .expect("add v1 and v2 in one batch");
    let batch_writes = store.sidecar_write_count() - writes_before;
    assert_eq!(
        batch_writes,
        1,
        "one batch is one bulk maintenance pass: one sidecar write; got {batch_writes}"
    );

    let snap = store.resident_snapshot_for_testing();
    let resident_live = (0..snap.count).filter(|&i| !snap.is_tombstoned(i)).count();
    assert_eq!(
        resident_live,
        2,
        "resident array must hold the target slot and the filler; live slots: {resident_live}"
    );

    assert_one_live_final_revision(&store);
    assert_sidecar_live_count(&side, 2);
}

/// Path: immediate sidecar-backed write across two calls. v1 is resident and on
/// disk when v2 of the same logical position arrives with a new model_version.
/// SPEC B-3e replacement is by logical position, so v1 is retired in the resident
/// array and in the sidecar.
#[test]
fn sidecar_revision_across_calls_keeps_only_the_final() {
    let scratch = scratch_dir();
    let db = tmp_db(scratch.path());
    let side = tmp_vec(scratch.path());
    let storage = sqlite_storage(&db.to_string_lossy());
    open_schema(&storage);
    let store = VectorStore::new(storage, Some(side.clone()));

    store.add_payloads(&[versioned_v1()]).expect("call 1: add v1");
    store.add_payloads(&[versioned_v2()]).expect("call 2: add v2");

    assert_one_live_final_revision(&store);
    assert_sidecar_live_count(&side, 1);
}
