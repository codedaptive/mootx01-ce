//! `fold_mutations` over one batch writes the same bytes as batches of one on
//! an on-disk SQLite estate, across the production reference chunk (500).
//! `batches_of_one` lives only here. `sqlite()` builds its store in a
//! `ScratchDir`, where the unit tests use their own temp-file guard; the other
//! helpers are copies of those in tests/wing_lexicon_fold_batch_tests/, which the
//! unit program keeps for its own tests.
use std::path::Path;
use std::sync::Arc;

use corpus_kit::corpus_provider_counts_store::CorpusProviderCountsStore;
use corpus_kit_providers::wing_lexicon_store::{WingLexiconChange, WingLexiconDocument, WingLexiconStore};
use persistence_kit::{BackendConfiguration, EstateConfiguration, IsolationLevel, SqliteStorage, Storage,
    StorageError, StorageTransaction, TypedValue};
use uuid::Uuid;

use crate::scratch::ScratchDir;

/// A scratch SQLite store, removed with its directory when the guard drops.
fn sqlite() -> (Arc<dyn Storage>, ScratchDir) {
    let scratch = ScratchDir::new("wing-fold-batch");
    (Arc::new(SqliteStorage::new(EstateConfiguration::new(Uuid::new_v4(),
        BackendConfiguration::Sqlite { path: scratch.file("estate.sqlite"), busy_timeout_secs: 5.0 })).unwrap()), scratch)
}

fn prepared(storage: Arc<dyn Storage>) -> (Arc<dyn Storage>, WingLexiconStore) {
    storage.migrate(&CorpusProviderCountsStore::schema_declaration()).unwrap();
    storage.migrate(&WingLexiconStore::payload_schema_declaration()).unwrap();
    let store = WingLexiconStore::new(storage.clone());
    (storage, store)
}

fn vector() -> serde_json::Value {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap().parent().unwrap()
        .join("Tests/Conformance/wing_lexicon_fold_v1.json");
    serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap()
}

fn document(value: &serde_json::Value) -> Option<WingLexiconDocument> {
    if value.is_null() { return None; }
    let text = match value.get("text") {
        Some(text) => text.as_str().unwrap().to_string(),
        None => value["repeat"]["unit"].as_str().unwrap().repeat(value["repeat"]["count"].as_u64().unwrap() as usize),
    };
    Some(WingLexiconDocument { id: value["id"].as_str().unwrap().into(), revision: value["revision"].as_i64().unwrap(),
        digest: value["digest"].as_str().unwrap().into(), text, raw_state: value["rawState"].as_i64().unwrap(),
        raw_sensitivity: value["rawSensitivity"].as_i64().unwrap() })
}

fn changes(wing: &serde_json::Value) -> Vec<WingLexiconChange> {
    wing["changes"].as_array().unwrap().iter().map(|c| WingLexiconChange {
        source_id: c["sourceID"].as_str().unwrap().into(),
        previous: document(&c["previous"]), current: document(&c["current"]),
    }).collect()
}

fn in_transaction(storage: &Arc<dyn Storage>, body: &mut dyn FnMut(&dyn StorageTransaction) -> Result<(), StorageError>) {
    storage.transaction(IsolationLevel::Serializable, body).unwrap();
}

fn fail(error: impl std::fmt::Display) -> StorageError { StorageError::BackendError { underlying: error.to_string() } }

/// The counts row (blob bytes, doc count, vocab size) and every reference as
/// (content id, revision, digest, updated_at), sorted.
fn snapshot(storage: &Arc<dyn Storage>) -> (Vec<(Vec<u8>, i64, i64)>, Vec<(String, i64, String, String)>) {
    let rows = storage.row_store();
    let mut counts: Vec<_> = rows.query("corpus_provider_counts", None, &[], None, None).unwrap().iter().map(|row| {
        let Some(TypedValue::Blob(bytes)) = row.get("counts") else { panic!("counts blob") };
        let int = |key: &str| match row.get(key) { Some(TypedValue::Int(n)) => *n, _ => panic!("{key}") };
        (bytes.clone(), int("doc_count"), int("vocab_size"))
    }).collect();
    counts.sort();
    let mut references: Vec<_> = rows.query("corpus_provider_count_references", None, &[], None, None).unwrap().iter().map(|row| {
        let text = |key: &str| match row.get(key) { Some(TypedValue::Text(s)) => s.clone(), _ => panic!("{key}") };
        let Some(TypedValue::Int(revision)) = row.get("revision") else { panic!("revision") };
        (text("content_id"), *revision, text("digest"), format!("{:?}", row.get("updated_at")))
    }).collect();
    references.sort();
    (counts, references)
}

/// Each change as its own batch of one, in arrival order, inside the same
/// transaction.
fn batches_of_one(store: &WingLexiconStore, wing_id: &str, batch: &[WingLexiconChange], now: i64,
                 tx: &dyn StorageTransaction) -> Result<(), StorageError> {
    let rows = tx.row_store();
    for change in batch { store.fold_mutations(wing_id, std::slice::from_ref(change), now, &rows).map_err(fail)?; }
    Ok(())
}

/// One batch against batches of one: byte-identical blobs and references
/// including `updated_at`. The per-change rules themselves are pinned by the
/// shared vector and by `ReferenceFold` (`one_batch_equals_the_reference_fold`,
/// in the unit program's tests/wing_lexicon_fold_batch_tests/shared_vector.rs).
#[test]
fn one_batch_equals_batches_of_one_on_sqlite() {
    let vector = vector();
    let now = vector["now"].as_i64().unwrap();
    // The vector's three sequences in one transaction per side, plus 501
    // inserts into one more wing: one id beyond REFERENCE_CHUNK = 500.
    let mut wings: Vec<(String, Vec<WingLexiconChange>)> = vector["wings"].as_array().unwrap().iter()
        .map(|w| (w["wingID"].as_str().unwrap().to_string(), changes(w))).collect();
    wings.push((BULK_WING.into(), bulk()));
    let (reference_storage, _reference_files) = sqlite();
    let (reference, reference_store) = prepared(reference_storage);
    in_transaction(&reference, &mut |tx| {
        for (wing_id, batch) in &wings { batches_of_one(&reference_store, wing_id, batch, now, tx)?; }
        Ok(())
    });
    let (batched_storage, _batched_files) = sqlite();
    let (batched, batched_store) = prepared(batched_storage);
    in_transaction(&batched, &mut |tx| {
        let rows = tx.row_store();
        for (wing_id, batch) in &wings { batched_store.fold_mutations(wing_id, batch, now, &rows).map_err(fail)?; }
        Ok(())
    });
    let (reference_counts, reference_refs) = snapshot(&reference);
    let (batched_counts, batched_refs) = snapshot(&batched);
    assert_eq!(reference_counts.len(), 4);
    assert_eq!(batched_counts, reference_counts, "blob bytes, doc count and vocab size per wing");
    assert_eq!(batched_refs, reference_refs, "references");
    assert!(batched_refs.iter().filter(|r| r.0.starts_with("bulk-")).count() == 501);
}

const BULK_WING: &str = "5d4c3b2a-1f0e-4d9c-8b7a-6f5e4d3c2b1a";

/// 501 inserts cross WingLexiconStore's REFERENCE_CHUNK = 500 by one id.
fn bulk() -> Vec<WingLexiconChange> {
    (0..501).map(|i| {
        let doc = WingLexiconDocument { id: format!("bulk-{i:04}"), revision: 1, digest: format!("bulk-digest-{i}"),
            text: format!("bulk anchor term{} shared words {}", i % 37, i % 11), raw_state: 0, raw_sensitivity: 0 };
        WingLexiconChange { source_id: doc.id.clone(), previous: None, current: Some(doc) }
    }).collect()
}
