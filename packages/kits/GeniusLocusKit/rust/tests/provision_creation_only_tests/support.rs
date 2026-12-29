// Shared setup for provision_creation_only_tests: the provision arguments,
// the new-database token, the in-memory and SQLite new sources, and the
// before/after readers (manifest rows, GLK schemas, stamp) and the refusal
// check.

use std::sync::Arc;

use corpus_kit::corpus::EmbeddingModelConfig;
use genius_locus_kit::coordinator::{
    EstateKind, EstateLifetime, EstateProvisionParams, GeniusLocusKitError, SyncMode,
};
use genius_locus_kit::estate_database_classifier::{classify, EstateDatabaseState};
use genius_locus_kit::estate_format::{EstateFormatStore, EstateFormatVersion};
use genius_locus_kit::NewEstateDatabase;
use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
use locus_kit::estate_types::OwnerCredentials;
use persistence_kit::inmemory::InMemoryStorage;
use persistence_kit::Storage;
use uuid::Uuid;

pub(super) const NOW: i64 = 1_700_000_000;

pub(super) fn params(kind: EstateKind) -> EstateProvisionParams {
    EstateProvisionParams {
        estate_name: "Creation only".to_string(),
        kind,
        zoom_window_low: 1,
        zoom_window_high: 10,
        framework_profile: "KnowledgeWork".to_string(),
        sync_mode: SyncMode::None,
        lifetime: EstateLifetime::Ephemeral,
    }
}

pub(super) fn models() -> Vec<EmbeddingModelConfig> {
    vec![EmbeddingModelConfig::Deterministic]
}

pub(super) fn owner() -> OwnerCredentials {
    OwnerCredentials::new("provision-creation-only")
}

pub(super) fn token(storage: &dyn Storage) -> NewEstateDatabase {
    match classify(storage) {
        Ok(EstateDatabaseState::New(token)) => token,
        other => panic!("a never-opened storage is new, got {other:?}"),
    }
}

/// A new source: classified, then the drawer store built over it.
pub(super) fn new_source() -> (NewEstateDatabase, Arc<dyn DrawerStore>, Arc<dyn Storage>) {
    let storage = Arc::new(InMemoryStorage::with_estate(Uuid::new_v4()));
    let new_database = token(storage.as_ref());
    let store = InMemoryDrawerStore::with_storage(Arc::clone(&storage), NOW, None).expect("drawer store");
    (new_database, Arc::new(store), storage)
}

/// Every manifest row, for a before/after comparison: a refusal before any
/// write leaves them exactly as they were (provision's first write is
/// `set_meta` on the manifest).
pub(super) fn manifest_rows(storage: &Arc<dyn Storage>) -> Vec<std::collections::BTreeMap<String, persistence_kit::TypedValue>> {
    storage
        .row_store()
        .query("manifest", None, &[], None, None)
        .expect("read the manifest")
        .into_iter()
        .map(|row| row.values)
        .collect()
}

/// The GLK schemas provision opens on a new store: none registered means
/// provision opened nothing.
pub(super) fn glk_layout_registered(storage: &Arc<dyn Storage>) -> Vec<String> {
    [
        genius_locus_kit::preferred_worker::PreferredWorkerStore::schema_declaration(),
        genius_locus_kit::derivations::DerivationStore::schema_declaration(),
        genius_locus_kit::estate_preference_table::EstatePreferenceTable::schema_declaration(),
        genius_locus_kit::hydration::composite_schema(),
    ]
    .into_iter()
    .filter(|schema| storage.current_schema_version_for(&schema.kit_id).expect("ledger") > 0)
    .map(|schema| schema.kit_id)
    .collect()
}

/// A new SQLite source at `dir/name`: the path classified, then the store built.
pub(super) fn new_sqlite_source(dir: &std::path::Path, name: &str) -> (NewEstateDatabase, Arc<dyn DrawerStore>, Arc<dyn Storage>) {
    let path = dir.join(name);
    let new_database = genius_locus_kit::estate_database_classifier::sqlite_file(&path)
        .expect("classify the path")
        .expect("an absent path is new");
    let store = locus_kit::drawer_store_sqlite::SqliteDrawerStore::from_path(&path.display().to_string(), NOW, None, 5.0)
        .expect("SQLite drawer store");
    let storage = store.storage().expect("the store exposes its storage");
    (new_database, Arc::new(store), storage)
}

pub(super) fn stamp_of(storage: &Arc<dyn Storage>) -> Option<EstateFormatVersion> {
    EstateFormatStore::new(Arc::clone(storage)).read_if_present().expect("read the stamp")
}

pub(super) fn assert_refused(outcome: Result<genius_locus_kit::EstateHandle, GeniusLocusKitError>, needle: &str) {
    match outcome {
        Err(GeniusLocusKitError::UnderlyingEstateFailure { reason }) => {
            assert!(reason.contains(needle), "the refusal names the cause ({needle}), got {reason}")
        }
        other => panic!("expected a refusal naming {needle}, got {other:?}"),
    }
}
