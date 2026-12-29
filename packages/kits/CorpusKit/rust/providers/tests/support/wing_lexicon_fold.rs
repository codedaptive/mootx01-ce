//! Fixtures for the wing lexicon fold cost and rollback tests: an in-memory
//! estate with the counts schema, documents and changes, one-transaction folds,
//! and the counts-row checkpoint as the store writes it.
//!
//! The validation programs (`tests/validation/fold_allocation_cost.rs`,
//! `tests/validation/fold_rollback_record_cost.rs`) and the integration program
//! (`tests/integration/main.rs`) each include this file with `#[path]`. A
//! program that uses only part of the surface would warn on the rest.
#![allow(dead_code)]

use std::collections::BTreeMap;
use std::sync::Arc;

use corpus_kit::corpus_provider_counts_store::{CorpusProviderCountsStore, PersistedCounts};
use corpus_kit_providers::wing_lexicon_store::{WingLexiconChange, WingLexiconDocument, WingLexiconStore};
use persistence_kit::inmemory::InMemoryStorage;
use persistence_kit::{
    BackendConfiguration, EstateConfiguration, IsolationLevel, Storage, StorageError, StorageTransaction,
};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

pub const WING: &str = "2f17c1ab-86b5-48a1-9d46-80e077660701";

/// The counts-row model version `WingLexiconStore` writes; the store keeps it
/// private, and the Swift twin spells the same literal.
pub const VERSION: &str = "wing-lexicon-current-v1";

/// The counts-row blob, field for field as `WingLexiconStore` writes it, so a
/// test can edit the pairs and write the row back in the same form.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Checkpoint {
    pub dirty: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub generation: Option<String>,
    pub membership_revision: String,
    pub pairs: BTreeMap<String, BTreeMap<String, u64>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
}

pub fn prepared() -> (Arc<dyn Storage>, WingLexiconStore) {
    let storage: Arc<dyn Storage> = Arc::new(InMemoryStorage::new(EstateConfiguration::new(
        Uuid::new_v4(), BackendConfiguration::InMemory,
    )));
    storage.migrate(&CorpusProviderCountsStore::schema_declaration()).unwrap();
    let store = WingLexiconStore::new(storage.clone());
    (storage, store)
}

pub fn doc(id: &str, revision: i64, text: &str) -> WingLexiconDocument {
    WingLexiconDocument { id: id.into(), revision, digest: format!("{id}-{revision}"),
        text: text.into(), raw_state: 0, raw_sensitivity: 0 }
}

pub fn change(previous: Option<&WingLexiconDocument>, current: &WingLexiconDocument) -> WingLexiconChange {
    WingLexiconChange { source_id: current.id.clone(), previous: previous.cloned(), current: Some(current.clone()) }
}

/// Folds `changes` in one `fold_mutations` call inside one transaction.
pub fn fold(storage: &Arc<dyn Storage>, store: &WingLexiconStore, changes: &[WingLexiconChange]) {
    storage.transaction(IsolationLevel::Serializable, &mut |tx: &dyn StorageTransaction| {
        store.fold_mutations(WING, changes, 1_790_000_000, &tx.row_store())
            .map_err(|error| StorageError::BackendError { underlying: error.to_string() })
    }).unwrap();
}

pub fn counts(storage: &Arc<dyn Storage>) -> PersistedCounts {
    CorpusProviderCountsStore::new(storage.clone())
        .load(&WingLexiconStore::model_id(WING).unwrap(), VERSION).unwrap().unwrap()
}

pub fn checkpoint(storage: &Arc<dyn Storage>) -> Checkpoint {
    serde_json::from_slice(&counts(storage).counts).unwrap()
}
