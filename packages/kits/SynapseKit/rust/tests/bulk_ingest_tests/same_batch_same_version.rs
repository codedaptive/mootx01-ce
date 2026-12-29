// codechi:test rit
//! A same-batch, same-version write keeps the last payload; deferred same-batch
//! revisions publish one slot.

use super::*;

/// Path: immediate memory-only write, one batch holding two `model_version "1"`
/// records of one logical position. Same version and same full key: the later
/// payload wins (SPEC B-3e).
#[test]
fn same_batch_same_version_memory_only_keeps_last_payload() {
    let storage: Arc<dyn Storage> = Arc::new(InMemoryStorage::with_estate(Uuid::new_v4()));
    open_schema(&storage);
    let store = VectorStore::new_no_sidecar(storage);

    store
        .add_payloads(&[
            position_input("versioned", 0, "test-model", "1", Engram::new(0, 0, 0, 0)),
            position_input("versioned", 0, "test-model", "1", Engram::new(7, 0, 0, 0)),
        ])
        .expect("add two version-1 records in one batch");

    assert_one_live_last_payload_same_version(&store);
}

/// Path: immediate sidecar-backed write, one batch holding two `model_version "1"`
/// records of one logical position. The later payload wins in the resident array
/// and in the sidecar on disk.
#[test]
fn same_batch_same_version_sidecar_keeps_last_payload() {
    let scratch = scratch_dir();
    let db = tmp_db(scratch.path());
    let side = tmp_vec(scratch.path());
    let storage = sqlite_storage(&db.to_string_lossy());
    open_schema(&storage);
    let store = VectorStore::new(storage, Some(side.clone()));

    store
        .add_payloads(&[
            position_input("versioned", 0, "test-model", "1", Engram::new(0, 0, 0, 0)),
            position_input("versioned", 0, "test-model", "1", Engram::new(7, 0, 0, 0)),
        ])
        .expect("add two version-1 records in one batch");

    assert_one_live_last_payload_same_version(&store);
    assert_sidecar_live_count(&side, 1);
}

/// Path: sidecar-backed deferred window. One batch holds v1 then v2 of one
/// logical position, then the window publishes. The window's one sidecar write
/// and the published index must each hold one live slot for the position.
#[test]
fn deferred_sidecar_same_batch_revision_publishes_one_slot() {
    let scratch = scratch_dir();
    let db = tmp_db(scratch.path());
    let side = tmp_vec(scratch.path());
    let storage = sqlite_storage(&db.to_string_lossy());
    open_schema(&storage);
    let store = VectorStore::new(storage, Some(side.clone()));

    store.begin_deferred_index().expect("begin window");
    store
        .add_payloads(&[versioned_v1(), versioned_v2()])
        .expect("add v1 and v2 in one batch");
    store.publish_resident_index().expect("publish");

    assert_one_live_final_revision(&store);
    assert_sidecar_live_count(&side, 1);
}

/// CONTROL. Path: memory-only deferred window with the same one-batch v1-then-v2
/// write, then publish. The publish step keeps the last revision of each logical
/// position before it touches the indexes, so this path yields one live slot
/// without relying on the early batch dedup. This test therefore does not
/// discriminate the early batch dedup alone. The discriminating check is a scratch
/// mutant that removes both the early batch dedup and the publish dedup.
#[test]
fn deferred_memory_only_same_batch_revision_publishes_one_slot() {
    let storage: Arc<dyn Storage> = Arc::new(InMemoryStorage::with_estate(Uuid::new_v4()));
    open_schema(&storage);
    let store = VectorStore::new_no_sidecar(storage);

    store.begin_deferred_index().expect("begin window");
    store
        .add_payloads(&[versioned_v1(), versioned_v2()])
        .expect("add v1 and v2 in one batch");
    store.publish_resident_index().expect("publish");

    assert_one_live_final_revision(&store);
}
