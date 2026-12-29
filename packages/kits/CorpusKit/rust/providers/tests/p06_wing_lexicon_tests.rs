// codechi:test rit
use std::sync::Arc;

use corpus_kit::corpus_provider_counts_store::CorpusProviderCountsStore;
use corpus_kit_providers::wing_lexicon_store::{
    WingLexiconChange, WingLexiconDocument, WingLexiconError, WingLexiconStore,
};
use persistence_kit::inmemory::InMemoryStorage;
use persistence_kit::{BackendConfiguration, EstateConfiguration, Storage};
use uuid::Uuid;

const WING: &str = "2f17c1ab-86b5-48a1-9d46-80e077660701";
const NOW: i64 = 1_790_000_000;

fn storage() -> Arc<dyn Storage> {
    Arc::new(InMemoryStorage::new(EstateConfiguration::new(
        Uuid::new_v4(), BackendConfiguration::InMemory,
    )))
}

fn doc(id: &str, revision: i64, text: &str) -> WingLexiconDocument {
    WingLexiconDocument {
        id: id.into(), revision, digest: format!("{}{}", id, revision), text: text.into(),
        raw_state: 0, raw_sensitivity: 0,
    }
}

fn change(source_id: &str, previous: Option<&WingLexiconDocument>, current: Option<&WingLexiconDocument>) -> WingLexiconChange {
    WingLexiconChange { source_id: source_id.into(), previous: previous.cloned(), current: current.cloned() }
}

fn cohort(rewritten: bool) -> Vec<WingLexiconDocument> {
    vec![
        doc("source-a", if rewritten { 2 } else { 1 },
            if rewritten { "anchor berry bright" } else { "anchor apple bright" }),
        doc("source-b", 1, "anchor apple calm"),
        doc("source-c", 1, "anchor apple clear"),
    ]
}

fn mutation(id: &str, previous: Option<&WingLexiconDocument>, current: Option<&WingLexiconDocument>) -> WingLexiconChange {
    WingLexiconChange { source_id: id.into(), previous: previous.cloned(), current: current.cloned() }
}

/// Fold `changes` in ONE call inside one transaction of `storage`.
fn fold(store: &WingLexiconStore, storage: &Arc<dyn Storage>, changes: &[WingLexiconChange], now: i64) {
    let mut block = |tx: &dyn persistence_kit::StorageTransaction| {
        store.fold_mutations(WING, changes, now, &tx.row_store())
            .map_err(|e| persistence_kit::StorageError::BackendError { underlying: e.to_string() })
    };
    storage.transaction(persistence_kit::IsolationLevel::Serializable, &mut block).unwrap();
}

fn lexicon_storage() -> (Arc<dyn Storage>, WingLexiconStore) {
    let storage = storage();
    storage.migrate(&CorpusProviderCountsStore::schema_declaration()).unwrap();
    storage.migrate(&WingLexiconStore::payload_schema_declaration()).unwrap();
    let store = WingLexiconStore::new(storage.clone());
    (storage, store)
}

fn counts_row(storage: &Arc<dyn Storage>) -> corpus_kit::corpus_provider_counts_store::PersistedCounts {
    CorpusProviderCountsStore::new(storage.clone())
        .load(&WingLexiconStore::model_id(WING).unwrap(), "wing-lexicon-current-v1").unwrap().unwrap()
}

#[test]
fn source_revisions_fold_once_and_rewrite_or_deletion_invalidates_the_lexicon() {
    let (storage, store) = lexicon_storage();
    let initial = cohort(false);
    fold(&store, &storage, &initial.iter().map(|d| mutation(&d.id, None, Some(d))).collect::<Vec<_>>(), NOW);
    let first = counts_row(&storage);
    assert_eq!(first.document_count, initial.len());
    fold(&store, &storage, &initial.iter().map(|d| mutation(&d.id, None, Some(d))).collect::<Vec<_>>(), NOW + 1);
    assert_eq!(counts_row(&storage).document_count, first.document_count,
        "replaying a source revision must not increment the admitted source count");

    // A rewrite without the old document cannot be subtracted: the wing is
    // marked for a rebuild instead of serving counts it cannot vouch for.
    let rewritten = cohort(true);
    fold(&store, &storage, &[mutation(&rewritten[0].id, None, Some(&rewritten[0]))], NOW + 2);
    let state: serde_json::Value = serde_json::from_slice(&counts_row(&storage).counts).unwrap();
    assert_eq!(state["reason"], "revisedSource");
    assert!(matches!(store.neighbours(WING, "anchor", 32), Err(WingLexiconError::Dirty)));
    assert!(store.owed_wings().unwrap().iter().any(|id| id == WING));

    let rebuilt = store.rebuild(WING, "membership-2", &rewritten, NOW + 3, 4_096, || Ok(true)).unwrap();
    assert!(rebuilt.completed);
    let neighbors = store.neighbours(WING, "anchor", 32).unwrap();
    assert_eq!(neighbors.generation, rebuilt.new_generation.unwrap());
    assert!(neighbors.neighbours.iter().any(|neighbor| neighbor.term_id == "apple"));

    store.mark_dirty(WING, "deletedSource", NOW + 4).unwrap();
    assert!(matches!(store.neighbours(WING, "anchor", 32), Err(WingLexiconError::Dirty)),
        "deletion must not expose a contaminated but apparently empty lexicon");
    assert!(store.owed_wings().unwrap().iter().any(|id| id == WING));
}

#[test]
fn mutation_folds_and_duplicate_replay_does_not_double_counts() {
    let (storage, store) = lexicon_storage();
    let initial = cohort(false); let revised = cohort(true);
    for row in &initial {
        let mut block = |tx: &dyn persistence_kit::StorageTransaction| {
            store.fold_mutations(WING, &[change(&row.id, None, Some(row))], NOW, &tx.row_store())
                .map_err(|e| persistence_kit::StorageError::BackendError { underlying: e.to_string() })
        };
        storage.transaction(persistence_kit::IsolationLevel::Serializable, &mut block).unwrap();
    }
    for _ in 0..2 {
        let mut block = |tx: &dyn persistence_kit::StorageTransaction| {
            store.fold_mutations(WING, &[change(&initial[0].id, Some(&initial[0]), Some(&revised[0]))], NOW, &tx.row_store())
                .map_err(|e| persistence_kit::StorageError::BackendError { underlying: e.to_string() })
        };
        storage.transaction(persistence_kit::IsolationLevel::Serializable, &mut block).unwrap();
    }
    let row = CorpusProviderCountsStore::new(storage.clone()).load(&WingLexiconStore::model_id(WING).unwrap(), "wing-lexicon-current-v1").unwrap().unwrap();
    assert_eq!(row.document_count, 3);
    assert!(store.rebuild(WING, "revised", &revised, NOW, 4096, || Ok(true)).unwrap().completed);
    assert!(!store.neighbours(WING, "berry", 32).unwrap().neighbours.is_empty());
}

/// A run of inserts, a rewrite with its old evidence, a rewrite without it
/// and a deletion: folded in one call they store exactly what folding them one
/// call (and one transaction) at a time stores, byte for byte, references too.
#[test]
fn batch_fold_stores_what_one_at_a_time_folds_store() {
    let docs: Vec<_> = (0..40).map(|i| doc(&format!("source-{i:02}"), 1,
        &format!("anchor term{} term{} shared words {}", i % 7, i % 11, i))).collect();
    let rewrite = doc("source-03", 2, "anchor rewritten body text");
    let blind = doc("source-05", 2, "anchor blind rewrite");
    let mut mutations: Vec<_> = docs.iter().map(|d| mutation(&d.id, None, Some(d))).collect();
    mutations.push(mutation("source-03", Some(&docs[3]), Some(&rewrite)));
    mutations.push(mutation("source-07", Some(&docs[7]), None));
    mutations.push(mutation("source-05", None, Some(&blind)));
    mutations.push(mutation("source-09", Some(&docs[9]), None));
    let (batched, batch_store) = lexicon_storage();
    fold(&batch_store, &batched, &mutations, NOW);
    let (single, single_store) = lexicon_storage();
    for one in &mutations { fold(&single_store, &single, std::slice::from_ref(one), NOW); }
    let (a, b) = (counts_row(&batched), counts_row(&single));
    assert_eq!(a.counts, b.counts);
    assert_eq!((a.document_count, a.vocab_size), (b.document_count, b.vocab_size));
    let model = WingLexiconStore::model_id(WING).unwrap();
    let refs = |s: &Arc<dyn Storage>| { let mut r: Vec<_> = CorpusProviderCountsStore::new(s.clone())
        .references(&model, "wing-lexicon-current-v1").unwrap().into_iter()
        .map(|r| (r.content_id, r.revision, r.digest)).collect(); r.sort(); r };
    assert_eq!(refs(&batched), refs(&single));
}

/// One 501-document batch reads the counts checkpoint once and writes it once,
/// not once per document or once per reference `IN` chunk: 501 ids span two
/// `WingLexiconStore` `REFERENCE_CHUNK` (500) chunks in both the reference lookup
/// and the reference delete loops.
#[test]
fn batch_fold_reads_and_writes_the_counts_checkpoint_once() {
    let (storage, store) = lexicon_storage();
    let docs: Vec<_> = (0..501).map(|i| doc(&format!("source-{i:05}"), 1,
        &format!("anchor word{} word{} batch", i % 13, i % 17))).collect();
    let mutations: Vec<_> = docs.iter().map(|d| mutation(&d.id, None, Some(d))).collect();
    let counter = Arc::new(CountsAccess::default());
    let mut block = |tx: &dyn persistence_kit::StorageTransaction| {
        let rows: Arc<dyn persistence_kit::RowStore> = Arc::new(CountingRows { base: tx.row_store(), access: counter.clone() });
        store.fold_mutations(WING, &mutations, NOW, &rows)
            .map_err(|e| persistence_kit::StorageError::BackendError { underlying: e.to_string() })
    };
    storage.transaction(persistence_kit::IsolationLevel::Serializable, &mut block).unwrap();
    assert_eq!(counter.reads.load(std::sync::atomic::Ordering::SeqCst), 1, "one checkpoint read for 501 drawers in two reference chunks");
    assert_eq!(counter.writes.load(std::sync::atomic::Ordering::SeqCst), 1, "one checkpoint write for 501 drawers in two reference chunks");
    assert_eq!(counts_row(&storage).document_count, 501);
}

#[derive(Default)]
struct CountsAccess { reads: std::sync::atomic::AtomicUsize, writes: std::sync::atomic::AtomicUsize }

/// Row store that counts reads and writes of the wing counts table.
struct CountingRows { base: Arc<dyn persistence_kit::RowStore>, access: Arc<CountsAccess> }
impl CountingRows {
    fn read(&self, table: &str) { if table == "corpus_provider_counts" { self.access.reads.fetch_add(1, std::sync::atomic::Ordering::SeqCst); } }
    fn write(&self, table: &str) { if table == "corpus_provider_counts" { self.access.writes.fetch_add(1, std::sync::atomic::Ordering::SeqCst); } }
}
mod counting_rows {
    use super::CountingRows;
    use persistence_kit::{RowStore, StorageRow, TypedValue, StoragePredicate, OrderClause, RowHandle};
    use persistence_kit::error::StorageResult;
    use std::collections::BTreeMap;
    impl RowStore for CountingRows {
        fn insert(&self, table: &str, values: BTreeMap<String, TypedValue>) -> StorageResult<RowHandle> { self.write(table); self.base.insert(table, values) }
        fn upsert(&self, table: &str, values: BTreeMap<String, TypedValue>, conflicts: &[String]) -> StorageResult<RowHandle> { self.write(table); self.base.upsert(table, values, conflicts) }
        fn update(&self, table: &str, values: BTreeMap<String, TypedValue>, predicate: &StoragePredicate) -> StorageResult<usize> { self.write(table); self.base.update(table, values, predicate) }
        fn delete(&self, table: &str, predicate: &StoragePredicate) -> StorageResult<usize> { self.write(table); self.base.delete(table, predicate) }
        fn insert_sync(&self, table: &str, values: BTreeMap<String, TypedValue>) -> StorageResult<RowHandle> { self.write(table); self.base.insert_sync(table, values) }
        fn upsert_sync(&self, table: &str, values: BTreeMap<String, TypedValue>, conflicts: &[String]) -> StorageResult<RowHandle> { self.write(table); self.base.upsert_sync(table, values, conflicts) }
        fn delete_sync(&self, table: &str, predicate: &StoragePredicate) -> StorageResult<usize> { self.write(table); self.base.delete_sync(table, predicate) }
        fn query(&self, table: &str, predicate: Option<&StoragePredicate>, order: &[OrderClause], limit: Option<usize>, offset: Option<usize>) -> StorageResult<Vec<StorageRow>> { self.read(table); self.base.query(table, predicate, order, limit, offset) }
        fn count(&self, table: &str, predicate: Option<&StoragePredicate>) -> StorageResult<usize> { self.read(table); self.base.count(table, predicate) }
        fn query_projected(&self, table: &str, columns: &[&str], predicate: Option<&StoragePredicate>, order: &[OrderClause], limit: Option<usize>, offset: Option<usize>) -> StorageResult<Vec<StorageRow>> { self.read(table); self.base.query_projected(table, columns, predicate, order, limit, offset) }
        fn query_skip_corrupt(&self, table: &str, predicate: Option<&StoragePredicate>, order: &[OrderClause], limit: Option<usize>, offset: Option<usize>) -> StorageResult<(Vec<StorageRow>, usize)> { self.read(table); self.base.query_skip_corrupt(table, predicate, order, limit, offset) }
        fn query_projected_skip_corrupt(&self, table: &str, columns: &[&str], predicate: Option<&StoragePredicate>, order: &[OrderClause], limit: Option<usize>, offset: Option<usize>) -> StorageResult<(Vec<StorageRow>, usize)> { self.read(table); self.base.query_projected_skip_corrupt(table, columns, predicate, order, limit, offset) }
        fn query_as_of(&self, table: &str, predicate: Option<&StoragePredicate>, order: &[OrderClause], limit: Option<usize>, offset: Option<usize>, as_of: Option<substrate_types::AsOfCoordinate>) -> StorageResult<Vec<StorageRow>> { self.read(table); self.base.query_as_of(table, predicate, order, limit, offset, as_of) }
        fn query_projected_as_of(&self, table: &str, columns: &[&str], predicate: Option<&StoragePredicate>, order: &[OrderClause], limit: Option<usize>, offset: Option<usize>, as_of: Option<substrate_types::AsOfCoordinate>) -> StorageResult<Vec<StorageRow>> { self.read(table); self.base.query_projected_as_of(table, columns, predicate, order, limit, offset, as_of) }
        fn query_skip_corrupt_as_of(&self, table: &str, predicate: Option<&StoragePredicate>, order: &[OrderClause], limit: Option<usize>, offset: Option<usize>, as_of: Option<substrate_types::AsOfCoordinate>) -> StorageResult<(Vec<StorageRow>, usize)> { self.read(table); self.base.query_skip_corrupt_as_of(table, predicate, order, limit, offset, as_of) }
    }
}
