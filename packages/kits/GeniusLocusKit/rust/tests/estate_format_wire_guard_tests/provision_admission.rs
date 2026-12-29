// codechi:test rit
// ---------------------------------------------------------------------------
// 3. Fresh provisioning: admission order, success and cleanup
// Past 150 lines: its four tests and the five provisioning helpers its two sub-pieces also use,
// just over the limit.
// ---------------------------------------------------------------------------

use std::sync::Arc;

use corpus_kit::corpus::EmbeddingModelConfig;
use genius_locus_kit::coordinator::{
    EstateKind, EstateLifetime, EstateProvisionParams, GeniusLocusKitError, SyncMode,
};
use genius_locus_kit::estate_database_classifier::{classify, EstateDatabaseState};
use genius_locus_kit::estate_format::EstateFormatVersion;
use genius_locus_kit::{EstateCoordinator, NewEstateDatabase};
use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
use locus_kit::estate_types::OwnerCredentials;
use persistence_kit::inmemory::InMemoryStorage;
use persistence_kit::Storage;
use uuid::Uuid;

use super::support::{new_sqlite_backing, stamp_of, NOW, OWNER};
use crate::scratch::ScratchDir;

mod encoder_write_failure;
mod failed_provision;

/// A source estate on its own in-memory storage, with a drawer store over
/// it. Returns the classifier's token (taken before the store opens on the
/// storage), the store and the storage it sits on.
fn source() -> (NewEstateDatabase, Arc<dyn DrawerStore>, Arc<dyn Storage>) {
    let storage = Arc::new(InMemoryStorage::with_estate(Uuid::new_v4()));
    let new_database = match classify(storage.as_ref()) {
        Ok(EstateDatabaseState::New(token)) => token,
        other => panic!("a never-opened storage is new, got {other:?}"),
    };
    let store = Arc::new(
        InMemoryDrawerStore::with_storage(Arc::clone(&storage), NOW, None)
            .expect("in-memory drawer store"),
    );
    (new_database, store as Arc<dyn DrawerStore>, storage as Arc<dyn Storage>)
}

fn params(kind: EstateKind) -> EstateProvisionParams {
    EstateProvisionParams {
        estate_name: "Admission".to_string(),
        kind,
        zoom_window_low: 1,
        zoom_window_high: 10,
        framework_profile: "KnowledgeWork".to_string(),
        sync_mode: SyncMode::None,
        lifetime: EstateLifetime::Durable,
    }
}

fn models() -> Vec<EmbeddingModelConfig> {
    vec![EmbeddingModelConfig::Deterministic]
}

fn owner() -> OwnerCredentials {
    OwnerCredentials::new(OWNER)
}

/// The wiring step fails with its engine-open refusal, as an empty model
/// list makes `CorpusContentEngine::open` refuse before any write.
fn assert_wiring_failure(outcome: Result<(), GeniusLocusKitError>) {
    match outcome {
        Err(GeniusLocusKitError::UnderlyingEstateFailure { reason }) => assert!(
            reason.contains("engine open failed"),
            "the wiring step must fail at the engine open, got {reason}"
        ),
        other => panic!("expected the wiring failure, got {other:?}"),
    }
}

#[test]
fn glk_fresh_provision_on_one_storage_admits_and_stamps_it() {
    let (new_database, store, storage) = source();
    let mut coord = EstateCoordinator::new();
    let handle = coord
        .provision(new_database, store, Arc::clone(&storage), None, owner(), params(EstateKind::Glk), models())
        .expect("fresh Glk provision on one storage");
    assert_eq!(stamp_of(&storage), Some(EstateFormatVersion::CURRENT));
    assert!(coord.has_corpus(&handle), "a fresh Glk provision wires the Corpus");
    assert!(coord.has_vector_store(&handle), "a fresh Glk provision wires the VectorStore");
}

#[test]
fn glk_fresh_provision_with_separate_backing_stamps_both_storages() {
    let scratch = ScratchDir::new("format-provision-glk");
    let (new_backing, backing) = new_sqlite_backing(scratch.path());
    let (new_database, store, storage) = source();
    let mut coord = EstateCoordinator::new();
    let handle = coord
        .provision(
            new_database,
            store,
            Arc::clone(&storage),
            Some(new_backing),
            owner(),
            params(EstateKind::Glk),
            models(),
        )
        .expect("fresh Glk provision with a separate backing");
    assert_eq!(stamp_of(&storage), Some(EstateFormatVersion::CURRENT), "source stamp");
    assert_eq!(stamp_of(&backing), Some(EstateFormatVersion::CURRENT), "backing stamp");
    assert!(coord.has_corpus(&handle), "a fresh Glk provision wires the Corpus");
    assert!(coord.has_vector_store(&handle), "a fresh Glk provision wires the VectorStore");
}

#[test]
fn corpus_only_fresh_provision_on_one_storage_admits_and_stamps_it() {
    let (new_database, store, storage) = source();
    let mut coord = EstateCoordinator::new();
    let handle = coord
        .provision(
            new_database,
            store,
            Arc::clone(&storage),
            None,
            owner(),
            params(EstateKind::CorpusOnly),
            models(),
        )
        .expect("fresh CorpusOnly provision on one storage");
    assert_eq!(stamp_of(&storage), Some(EstateFormatVersion::CURRENT));
    assert!(coord.has_corpus(&handle), "a CorpusOnly provision wires the Corpus");
    assert!(!coord.has_vector_store(&handle), "a CorpusOnly provision wires no VectorStore");
}

#[test]
fn corpus_only_fresh_provision_with_separate_backing_stamps_both_storages() {
    let scratch = ScratchDir::new("format-provision-corpus");
    let (new_backing, backing) = new_sqlite_backing(scratch.path());
    let (new_database, store, storage) = source();
    let mut coord = EstateCoordinator::new();
    let handle = coord
        .provision(
            new_database,
            store,
            Arc::clone(&storage),
            Some(new_backing),
            owner(),
            params(EstateKind::CorpusOnly),
            models(),
        )
        .expect("fresh CorpusOnly provision with a separate backing");
    assert_eq!(stamp_of(&storage), Some(EstateFormatVersion::CURRENT), "source stamp");
    assert_eq!(stamp_of(&backing), Some(EstateFormatVersion::CURRENT), "backing stamp");
    assert!(coord.has_corpus(&handle), "a CorpusOnly provision wires the Corpus");
    assert!(!coord.has_vector_store(&handle), "a CorpusOnly provision wires no VectorStore");
}
