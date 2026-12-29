// codechi:test rit
// reset_tests.rs: the counts and basis resets: order, rollback and delete faults.

use crate::basis_store::BasisStore;
use crate::corpus_provider_counts_store::CorpusProviderCountsStore;
use crate::engine::ingest_accounting_schema::read_checkpoint;
use crate::error::{CorpusKitError, CorpusKitResult};
use crate::TrainableEmbeddingBasis;
use persistence_kit::{IsolationLevel, RowStore, Storage, StorageError, StorageResult};
use std::sync::{Arc, Mutex};
use super::checkpoint_rows::estate_values;
use super::delete_recorder::DeleteRecorder;
use super::provider_fixtures::{basis_trained, counted, persist, persist_basis};
use super::real_provider::fresh_ri;
use super::storage_fixtures::{full_storage, in_transaction, to_storage_error};
use super::test_constants::{CHECKPOINTS, MODEL_VERSION, NOW_MILLIS, SPLIT_MODEL};

fn seeded_reset_storage() -> Arc<dyn Storage> {
    let storage = full_storage();
    let ri = counted(fresh_ri());
    persist(&storage, &ri);
    persist_basis(&storage, &basis_trained(fresh_ri()));
    storage
}

#[test]
fn reset_order_and_transaction_rollback() {
    // Order: references, counts, v3 vocabulary, v4 dictionary, v4 payload.
    let storage = seeded_reset_storage();
    let counts = CorpusProviderCountsStore::new(Arc::clone(&storage));
    let deletes = Arc::new(Mutex::new(Vec::new()));
    storage
        .transaction(IsolationLevel::Serializable, &mut |txn| {
            let recorder: Arc<dyn RowStore> = Arc::new(DeleteRecorder {
                inner: txn.row_store(),
                deletes: Arc::clone(&deletes),
                fail_on: None,
            });
            counts.delete_all_into(&recorder, &CorpusProviderCountsStore::COUNTS_TABLES).map_err(to_storage_error)
        })
        .expect("reset counts");
    let expected: Vec<String> = [
        "corpus_provider_count_references",
        "corpus_provider_counts",
        "corpus_provider_vocab",
        "corpus_provider_term_dictionary",
        "corpus_provider_term_payload",
    ]
    .iter()
    .map(|table| table.to_string())
    .collect();
    assert_eq!(*deletes.lock().unwrap(), expected, "whole-reset delete order");

    // Rollback: a failing block leaves counts, basis, term rows and the checkpoint as they were.
    let storage = seeded_reset_storage();
    let counts = CorpusProviderCountsStore::new(Arc::clone(&storage));
    let basis = BasisStore::new(Arc::clone(&storage));
    let term_rows = counts
        .load_term_payloads(SPLIT_MODEL)
        .expect("payloads before the reset")
        .len();
    let outcome = storage.transaction(IsolationLevel::Serializable, &mut |txn| {
        let rows = txn.row_store();
        counts.delete_all_into(&rows, &CorpusProviderCountsStore::COUNTS_TABLES).map_err(to_storage_error)?;
        basis.delete_all_into(&rows).map_err(to_storage_error)?;
        rows.insert(CHECKPOINTS, estate_values("ready", 1, 2, 2))?;
        Err(StorageError::BackendUnavailable {
            reason: "forced failure after the reset".to_string(),
        })
    });
    assert!(outcome.is_err(), "the forced failure surfaces");
    assert!(
        counts.load(SPLIT_MODEL, MODEL_VERSION).expect("counts").is_some(),
        "counts row restored"
    );
    assert_eq!(
        counts.load_term_payloads(SPLIT_MODEL).expect("payloads").len(),
        term_rows,
        "term rows restored"
    );
    assert!(
        basis.load(SPLIT_MODEL, MODEL_VERSION).expect("basis").is_some(),
        "basis restored"
    );
    assert_eq!(
        in_transaction(&storage, |rows| read_checkpoint("estate", "", rows))
            .map(|row| row.is_none()),
        Ok(true),
        "the checkpoint written inside the failed block is rolled back"
    );

    // Commit: the same resets and the checkpoint row land together.
    storage
        .transaction(IsolationLevel::Serializable, &mut |txn| {
            let rows = txn.row_store();
            counts.delete_all_into(&rows, &CorpusProviderCountsStore::COUNTS_TABLES).map_err(to_storage_error)?;
            basis.delete_all_into(&rows).map_err(to_storage_error)?;
            rows.insert(CHECKPOINTS, estate_values("ready", 1, 2, 2))?;
            Ok(())
        })
        .expect("reset commits");
    assert_eq!(counts.load(SPLIT_MODEL, MODEL_VERSION), Ok(None), "counts reset");
    assert!(
        counts.load_term_payloads(SPLIT_MODEL).expect("payloads").is_empty(),
        "term rows reset"
    );
    assert_eq!(basis.load(SPLIT_MODEL, MODEL_VERSION), Ok(None), "basis reset");
    assert_eq!(
        in_transaction(&storage, |rows| read_checkpoint("estate", "", rows))
            .map(|row| row.is_some()),
        Ok(true),
        "checkpoint committed with the reset"
    );
}

const BASIS_TABLE: &str = "corpus_provider_basis";
const BASIS_META_TABLE: &str = "corpus_provider_basis_meta";

/// Every table the counts and basis resets touch, sorted and formatted row by row.
fn table_snapshot(storage: &Arc<dyn Storage>) -> Vec<(String, Vec<String>)> {
    CorpusProviderCountsStore::COUNTS_TABLES
        .iter()
        .copied()
        .chain([BASIS_META_TABLE, BASIS_TABLE])
        .map(|table| {
            let mut rows: Vec<String> = storage
                .row_store()
                .query(table, None, &[], None, None)
                .expect("snapshot read")
                .iter()
                .map(|row| format!("{row:?}"))
                .collect();
            rows.sort();
            (table.to_string(), rows)
        })
        .collect()
}

/// Runs `reset` in one caller transaction whose deletes fail on `fail_on`. Returns the
/// reset's own result, taken before the store error is flattened, and the transaction's outcome.
fn faulted_reset(
    storage: &Arc<dyn Storage>,
    events: &Arc<Mutex<Vec<String>>>,
    fail_on: &str,
    reset: impl Fn(&Arc<dyn RowStore>) -> CorpusKitResult<()>,
) -> (CorpusKitResult<()>, StorageResult<()>) {
    let mut captured = None;
    let outcome = storage.transaction(IsolationLevel::Serializable, &mut |txn| {
        let rows: Arc<dyn RowStore> = Arc::new(DeleteRecorder {
            inner: txn.row_store(),
            deletes: Arc::clone(events),
            fail_on: Some(fail_on.to_string()),
        });
        let result = reset(&rows);
        captured = Some(result.clone());
        result.map_err(to_storage_error)
    });
    (captured.expect("the reset ran"), outcome)
}

/// Seeds every counts table and the basis: v4 term rows, a v3 vocabulary row, one reference.
fn seeded_for_fault() -> Arc<dyn Storage> {
    let storage = seeded_reset_storage();
    let terms = counted(fresh_ri())
        .decompose_counts()
        .expect("RandomIndexing decomposes")
        .1;
    let counts = CorpusProviderCountsStore::new(Arc::clone(&storage));
    counts
        .replace_vocab_into(SPLIT_MODEL, MODEL_VERSION, &terms, &storage.row_store())
        .expect("v3 vocabulary");
    counts
        .upsert_reference_into(
            &crate::corpus_provider_counts_store::PersistedCountsReference {
                model_id: SPLIT_MODEL.to_string(),
                model_version: MODEL_VERSION.to_string(),
                content_id: "rec-000".to_string(),
                revision: 1,
                digest: "digest-rec-000".to_string(),
                updated_at_millis: NOW_MILLIS,
                flags: 0,
                growth_term_digests: Vec::new(),
            },
            &storage.row_store(),
        )
        .expect("counts reference");
    storage
}

#[test]
fn reset_delete_fault_stops_and_rolls_back() {
    let storage = seeded_for_fault();
    let counts = CorpusProviderCountsStore::new(Arc::clone(&storage));
    let basis = BasisStore::new(Arc::clone(&storage));
    let before = table_snapshot(&storage);

    // Whole counts reset: a fault on each table in turn.
    for (index, fail_on) in CorpusProviderCountsStore::COUNTS_TABLES.iter().enumerate() {
        let events = Arc::new(Mutex::new(Vec::new()));
        let (captured, outcome) = faulted_reset(&storage, &events, fail_on, |rows| {
            counts.delete_all_into(rows, &CorpusProviderCountsStore::COUNTS_TABLES)
        });
        assert!(
            matches!(captured.as_ref().err(), Some(CorpusKitError::StoreUnavailable(_))),
            "a fault on {fail_on} surfaces as StoreUnavailable"
        );
        assert!(outcome.is_err(), "the caller transaction fails on {fail_on}");
        assert_eq!(
            *events.lock().unwrap(),
            CorpusProviderCountsStore::COUNTS_TABLES[..=index]
                .iter()
                .map(|table| table.to_string())
                .collect::<Vec<_>>(),
            "no delete runs after the fault on {fail_on}"
        );
        assert_eq!(
            table_snapshot(&storage),
            before,
            "rollback after {fail_on} leaves every row byte-exact"
        );
    }

    // Composed block: the basis delete first, then the counts reset.
    let composed = |rows: &Arc<dyn RowStore>| {
        basis.delete_all_into(rows)?;
        counts.delete_all_into(rows, &CorpusProviderCountsStore::COUNTS_TABLES)
    };
    let events = Arc::new(Mutex::new(Vec::new()));
    let (captured, outcome) = faulted_reset(&storage, &events, BASIS_TABLE, composed);
    assert!(
        matches!(captured.as_ref().err(), Some(CorpusKitError::StoreUnavailable(_))),
        "a basis fault surfaces as StoreUnavailable"
    );
    assert!(outcome.is_err(), "the composed transaction fails on the basis delete");
    assert_eq!(
        *events.lock().unwrap(),
        vec![BASIS_META_TABLE.to_string(), BASIS_TABLE.to_string()],
        "a basis fault stops before the counts reset"
    );
    assert_eq!(table_snapshot(&storage), before, "basis rollback is byte-exact");

    for (index, fail_on) in CorpusProviderCountsStore::COUNTS_TABLES.iter().enumerate() {
        let events = Arc::new(Mutex::new(Vec::new()));
        let (captured, outcome) = faulted_reset(&storage, &events, fail_on, composed);
        assert!(
            matches!(captured.as_ref().err(), Some(CorpusKitError::StoreUnavailable(_))),
            "a counts fault on {fail_on} after the basis surfaces as StoreUnavailable"
        );
        assert!(outcome.is_err(), "the composed transaction fails on {fail_on}");
        let mut expected = vec![BASIS_META_TABLE.to_string(), BASIS_TABLE.to_string()];
        expected.extend(CorpusProviderCountsStore::COUNTS_TABLES[..=index].iter().map(|table| table.to_string()));
        assert_eq!(
            *events.lock().unwrap(),
            expected,
            "the basis delete ran, then no delete after the fault on {fail_on}"
        );
        assert_eq!(
            table_snapshot(&storage),
            before,
            "composed rollback after {fail_on} restores the basis and counts rows byte-exact"
        );
    }
}
