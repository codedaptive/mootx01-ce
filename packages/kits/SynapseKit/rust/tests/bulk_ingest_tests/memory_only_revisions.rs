// codechi:test rit
//! Memory-only revisions, immediate, deferred and flushed by back pressure, leave one
//! live slot.

use super::*;

/// Path: immediate memory-only write, no deferred window. `add_payloads` reaches
/// the memory-only branch of `add_payloads_into`, which merges the batch into the
/// resident snapshot with `merge_batch_into_snapshot`, so v2 replaces v1 in the
/// write that lands it.
#[test]
fn memory_only_immediate_revision_leaves_one_live_slot() {
    let storage: Arc<dyn Storage> = Arc::new(InMemoryStorage::with_estate(Uuid::new_v4()));
    open_schema(&storage);
    let store = VectorStore::new_no_sidecar(storage);

    store.add_payloads(&[versioned_v1()]).expect("add v1");
    store.add_payloads(&[versioned_v2()]).expect("add v2");

    assert_one_live_final_revision(&store);
}

/// Path: deferred window, incremental publish. v2 is written inside the window,
/// so its record waits in `deferred_pending_records`, and the replaced v1 key is
/// recorded in `deferred_replaced_keys`. The publish delta is one record, at most
/// `INCREMENTAL_PUBLISH_LIMIT` (256), so `publish_resident_index_locked` takes its
/// incremental branch. That branch removes the replaced keys from the indexes and
/// does not call `merge_batch_into_snapshot`.
#[test]
fn memory_only_deferred_incremental_publish_revision_leaves_one_live_slot() {
    let storage: Arc<dyn Storage> = Arc::new(InMemoryStorage::with_estate(Uuid::new_v4()));
    open_schema(&storage);
    let store = VectorStore::new_no_sidecar(storage);

    store.add_payloads(&[versioned_v1()]).expect("add v1");
    store.begin_deferred_index().expect("begin window");
    store.add_payloads(&[versioned_v2()]).expect("add v2");
    store.publish_resident_index().expect("publish");

    assert_one_live_final_revision(&store);
}

/// Path: deferred window, full publish. v2 and 256 fillers go in one batch, so
/// the publish delta is 257 records, above `INCREMENTAL_PUBLISH_LIMIT` (256).
/// `publish_resident_index_locked` takes its full branch and merges the delta into
/// the published snapshot with `merge_batch_into_snapshot`.
#[test]
fn memory_only_deferred_full_publish_revision_leaves_one_live_slot() {
    let storage: Arc<dyn Storage> = Arc::new(InMemoryStorage::with_estate(Uuid::new_v4()));
    open_schema(&storage);
    let store = VectorStore::new_no_sidecar(storage);

    store.add_payloads(&[versioned_v1()]).expect("add v1");
    store.begin_deferred_index().expect("begin window");
    // 1 revision + 256 fillers = 257 publish records, one more than the
    // incremental limit of 256.
    let mut batch = vec![versioned_v2()];
    batch.extend(fillers(256));
    store.add_payloads(&batch).expect("add v2 and 256 fillers");
    store.publish_resident_index().expect("publish");

    assert_one_live_final_revision(&store);
}

/// Path: the back-pressure flush inside a deferred window. The deferred-pending
/// limit is 0, so the first deferred record is over the limit and
/// `add_payloads_into` calls `flush_deferred_pending` inside the `add_payloads`
/// call. The flush merges the pending v2 into the resident snapshot that holds v1
/// with `merge_batch_into_snapshot`. The window stays open until
/// `publish_resident_index`, which then finds nothing pending.
#[test]
fn memory_only_back_pressure_flush_revision_leaves_one_live_slot() {
    let storage: Arc<dyn Storage> = Arc::new(InMemoryStorage::with_estate(Uuid::new_v4()));
    open_schema(&storage);
    // Limit 0: the first deferred record is over the limit, so the flush fires on
    // the v2 write itself and no filler is needed. The MIH threshold and band
    // count are the default-tuned values (50_000, M16), as in `VectorStore::new`.
    let store = VectorStore::new_with_deferred_limit(storage, None, 50_000, MIHBandCount::M16, 0);

    store.add_payloads(&[versioned_v1()]).expect("add v1");
    store.begin_deferred_index().expect("begin window");
    store.add_payloads(&[versioned_v2()]).expect("add v2");
    assert_flushed_revision_before_publish(&store);
    store.publish_resident_index().expect("publish");

    assert_one_live_final_revision(&store);
}
