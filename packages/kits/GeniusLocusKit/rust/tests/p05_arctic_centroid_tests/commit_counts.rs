// codechi:test rit
use std::sync::Arc;

use locus_kit::drawer_operational::CaptureChannel;
use locus_kit::estate_types::LatticeAnchor;
use locus_kit::frames::CaptureFrame;
use persistence_kit::inmemory::InMemoryStorage;
use persistence_kit::{BackendConfiguration, EstateConfiguration, Storage};
use uuid::Uuid;

use super::support::{add_encoded_drawers, environment_on, FixedEncoder, NOW};

// MARK: commits per fold (Swift twin: foldCommitsAreFixedPerBatch)

mod commit_counting {
    use std::collections::BTreeMap;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::sync::Arc;
    use persistence_kit::error::StorageResult;
    use persistence_kit::{EstateConfiguration, IsolationLevel, OrderClause, RowHandle, RowStore, SchemaDeclaration,
        SchemaKitRenameOutcome, Storage, StorageObserver, StoragePredicate, StorageRow, StorageTransaction, TypedValue};

    /// Counts the commits made through a storage: each committed `transaction` block, and each
    /// write issued through the storage's own row store (an autocommit; a block's writes go
    /// through the block's own handle and are not counted). On SQLite each is one commit and one
    /// WAL autocheckpoint check.
    #[derive(Default)]
    pub struct Counter { commits: AtomicUsize }
    impl Counter {
        pub fn count(&self) -> usize { self.commits.load(Ordering::SeqCst) }
        fn write(&self) { self.commits.fetch_add(1, Ordering::SeqCst); }
    }
    pub struct CommitCountingStorage { pub inner: Arc<dyn Storage>, pub counter: Arc<Counter> }
    impl Storage for CommitCountingStorage {
        fn configuration(&self) -> &EstateConfiguration { self.inner.configuration() }
        fn row_store(&self) -> Arc<dyn RowStore> { Arc::new(Rows { base: self.inner.row_store(), counter: self.counter.clone() }) }
        fn blob_store(&self) -> Arc<dyn persistence_kit::BlobStore> { self.inner.blob_store() }
        fn audit_log(&self) -> Arc<dyn persistence_kit::AuditLog> { self.inner.audit_log() }
        fn observer(&self) -> Arc<dyn StorageObserver> { self.inner.observer() }
        fn open(&self, schema: &SchemaDeclaration) -> StorageResult<()> { self.inner.open(schema) }
        fn open_existing(&self, schema: &SchemaDeclaration) -> StorageResult<()> { self.inner.open_existing(schema) }
        fn table_exists(&self, name: &str) -> StorageResult<bool> { self.inner.table_exists(name) }
        fn has_no_tables(&self) -> StorageResult<bool> { self.inner.has_no_tables() }
        fn schema_ledger_version_for(&self, kit_id: &str) -> StorageResult<persistence_kit::SchemaLedgerVersion> { self.inner.schema_ledger_version_for(kit_id) }
        fn close(&self) -> StorageResult<()> { self.inner.close() }
        fn current_schema_version(&self) -> StorageResult<i32> { self.inner.current_schema_version() }
        fn current_schema_version_for(&self, kit_id: &str) -> StorageResult<i32> { self.inner.current_schema_version_for(kit_id) }
        fn rename_schema_kit(&self, old_kit_id: &str, new_kit_id: &str) -> StorageResult<SchemaKitRenameOutcome> { self.inner.rename_schema_kit(old_kit_id, new_kit_id) }
        fn migrate(&self, schema: &SchemaDeclaration) -> StorageResult<()> { self.inner.migrate(schema) }
        fn transaction(&self, isolation: IsolationLevel, block: &mut dyn FnMut(&dyn StorageTransaction) -> StorageResult<()>) -> StorageResult<()> {
            let result = self.inner.transaction(isolation, block);
            if result.is_ok() { self.counter.commits.fetch_add(1, Ordering::SeqCst); }
            result
        }
    }
    struct Rows { base: Arc<dyn RowStore>, counter: Arc<Counter> }
    impl RowStore for Rows {
        fn insert(&self, table: &str, values: BTreeMap<String, TypedValue>) -> StorageResult<RowHandle> { let r = self.base.insert(table, values); self.counter.write(); r }
        fn upsert(&self, table: &str, values: BTreeMap<String, TypedValue>, conflicts: &[String]) -> StorageResult<RowHandle> { let r = self.base.upsert(table, values, conflicts); self.counter.write(); r }
        fn update(&self, table: &str, values: BTreeMap<String, TypedValue>, predicate: &StoragePredicate) -> StorageResult<usize> { let r = self.base.update(table, values, predicate); self.counter.write(); r }
        fn delete(&self, table: &str, predicate: &StoragePredicate) -> StorageResult<usize> { let r = self.base.delete(table, predicate); self.counter.write(); r }
        fn insert_sync(&self, table: &str, values: BTreeMap<String, TypedValue>) -> StorageResult<RowHandle> { let r = self.base.insert_sync(table, values); self.counter.write(); r }
        fn upsert_sync(&self, table: &str, values: BTreeMap<String, TypedValue>, conflicts: &[String]) -> StorageResult<RowHandle> { let r = self.base.upsert_sync(table, values, conflicts); self.counter.write(); r }
        fn delete_sync(&self, table: &str, predicate: &StoragePredicate) -> StorageResult<usize> { let r = self.base.delete_sync(table, predicate); self.counter.write(); r }
        fn query(&self, table: &str, predicate: Option<&StoragePredicate>, order: &[OrderClause], limit: Option<usize>, offset: Option<usize>) -> StorageResult<Vec<StorageRow>> { self.base.query(table, predicate, order, limit, offset) }
        fn count(&self, table: &str, predicate: Option<&StoragePredicate>) -> StorageResult<usize> { self.base.count(table, predicate) }
        fn query_projected(&self, table: &str, columns: &[&str], predicate: Option<&StoragePredicate>, order: &[OrderClause], limit: Option<usize>, offset: Option<usize>) -> StorageResult<Vec<StorageRow>> { self.base.query_projected(table, columns, predicate, order, limit, offset) }
        fn query_skip_corrupt(&self, table: &str, predicate: Option<&StoragePredicate>, order: &[OrderClause], limit: Option<usize>, offset: Option<usize>) -> StorageResult<(Vec<StorageRow>, usize)> { self.base.query_skip_corrupt(table, predicate, order, limit, offset) }
        fn query_projected_skip_corrupt(&self, table: &str, columns: &[&str], predicate: Option<&StoragePredicate>, order: &[OrderClause], limit: Option<usize>, offset: Option<usize>) -> StorageResult<(Vec<StorageRow>, usize)> { self.base.query_projected_skip_corrupt(table, columns, predicate, order, limit, offset) }
        fn query_as_of(&self, table: &str, predicate: Option<&StoragePredicate>, order: &[OrderClause], limit: Option<usize>, offset: Option<usize>, as_of: Option<substrate_types::AsOfCoordinate>) -> StorageResult<Vec<StorageRow>> { self.base.query_as_of(table, predicate, order, limit, offset, as_of) }
        fn query_projected_as_of(&self, table: &str, columns: &[&str], predicate: Option<&StoragePredicate>, order: &[OrderClause], limit: Option<usize>, offset: Option<usize>, as_of: Option<substrate_types::AsOfCoordinate>) -> StorageResult<Vec<StorageRow>> { self.base.query_projected_as_of(table, columns, predicate, order, limit, offset, as_of) }
        fn query_skip_corrupt_as_of(&self, table: &str, predicate: Option<&StoragePredicate>, order: &[OrderClause], limit: Option<usize>, offset: Option<usize>, as_of: Option<substrate_types::AsOfCoordinate>) -> StorageResult<(Vec<StorageRow>, usize)> { self.base.query_skip_corrupt_as_of(table, predicate, order, limit, offset, as_of) }
    }
}

/// A fold commits its container vectors in two transactions, however many containers it touches.
/// Twin of Swift `foldCommitsAreFixedPerBatch`.
#[test]
fn fold_commits_are_fixed_per_batch() {
    let counter = Arc::new(commit_counting::Counter::default());
    let inner: Arc<dyn Storage> = Arc::new(InMemoryStorage::new(EstateConfiguration::new(Uuid::new_v4(), BackendConfiguration::InMemory)));
    let storage: Arc<dyn Storage> = Arc::new(commit_counting::CommitCountingStorage { inner, counter: counter.clone() });
    let (fixture, coordinator, handle, vectors, _, _) = environment_on(storage);
    for room in 0..6 {
        let seed = add_encoded_drawers(&coordinator, &handle, &vectors, &format!("commit-{room}"), 3, &format!("c{room}"), &fixture.model_version);
        coordinator.fold_freshly_encoded_container_centroid_sources(&handle, &seed, NOW).unwrap();
    }
    // One new drawer in one room, then one in each of six rooms: every touched room and the wing
    // republish and retire their old vector.
    let mut commits = Vec::new();
    for rooms in [1usize, 6] {
        let mut batch = Vec::new();
        for room in 0..rooms {
            batch.extend(add_encoded_drawers(&coordinator, &handle, &vectors, &format!("commit-{room}"), 1, &format!("n{rooms}-{room}"), &fixture.model_version));
        }
        let before = counter.count();
        coordinator.fold_freshly_encoded_container_centroid_sources(&handle, &batch, NOW).unwrap();
        commits.push(counter.count() - before);
    }
    println!("COMMITS per fold (vector store), 1 room / 6 rooms: {commits:?}");
    // One transaction of upserts before the checkpoint commit, one of deletes after it.
    assert_eq!(commits, vec![2, 2], "vector-store commits per fold");
}

#[test]
fn span_batch_commits_are_fixed() {
    let counter = Arc::new(commit_counting::Counter::default());
    let inner: Arc<dyn Storage> = Arc::new(InMemoryStorage::new(EstateConfiguration::new(Uuid::new_v4(), BackendConfiguration::InMemory)));
    // The vector store's own commit-counting storage: every commit counted is the batch's vector
    // store work (span rows, the centroid fold's container vectors, the fact batch).
    let storage: Arc<dyn Storage> = Arc::new(commit_counting::CommitCountingStorage { inner, counter: counter.clone() });
    let (_, coordinator, handle, vectors, _, _) = environment_on(storage);
    for room in 0..3 {
        for i in 0..5 {
            let mut frame = CaptureFrame::new(format!("span commit drawer {i} of room {room} with enough words to be a source"),
                CaptureChannel::Typed, format!("span-{room}"), LatticeAnchor::udc("000"), "p05-tests", "p05-fixed");
            frame.wing = Some("engineering".into());
            coordinator.estate_for(&handle).unwrap().capture(frame, NOW).unwrap();
        }
    }
    let owed = coordinator.estate_for(&handle).unwrap().count_span_index_debt().unwrap();
    let before = counter.count();
    let encoder = FixedEncoder::new();
    let paid = coordinator.run_span_encode_batch_with(&handle, Some(&encoder), &vectors, 64, NOW).unwrap() as usize;
    let commits = counter.count() - before;
    println!("COMMITS per span batch (vector store): {commits} for {paid} drawers");
    assert!(paid == owed && paid >= 15);
    assert_eq!(commits, paid.div_ceil(8) + 2, "vector-store commits for a batch of {paid} drawers: {commits}");
    assert_eq!(coordinator.estate_for(&handle).unwrap().count_span_index_debt().unwrap(), 0);
}
