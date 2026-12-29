// codechi:test rit
// Past 150 lines: its six separate-storage provision and destroy tests, kept together.

use std::sync::Arc;
use corpus_kit::corpus::EmbeddingModelConfig;
use genius_locus_kit::coordinator::{EstateCoordinator, EstateMountState};
use genius_locus_kit::EstateBackingStorage;
use locus_kit::estate_types::OwnerCredentials;
use persistence_kit::inmemory::InMemoryStorage;
use persistence_kit::storage::Storage;
use uuid::Uuid;

use super::support::{make_stores, glk_params, corpus_only_params};

// MARK: - T12: separate corpus_storage path

/// provision(Glk) with a separate `corpus_storage` wires Corpus and VectorStore on
/// the corpus-storage backend, not the estate's primary storage.
///
/// This mirrors Swift's `provision(newDatabase:storage:corpusStorage:owner:params:embeddingModels:)`
/// two-storage path: the LocusKit estate lives on `storage`, and the Corpus +
/// VectorStore live on `corpus_storage`'s storage, a new InMemory database
/// passed with its classifier token.
#[test]
// slow: provision seeds hint drawers whose SSC-facts enrichment calls eidetic_lib::lookup, and may wait for the once-per-process FDC load started in the background at estate open (first_capture_warmup.rs).
fn t12a_provision_glk_with_separate_corpus_storage_wires_both_sub_stores() {
    let mut coord = EstateCoordinator::new();
    let (new_database, primary_store, primary_storage) = make_stores();
    // Separate corpus storage: a second InMemoryStorage exclusively for Corpus/VectorStore.
    let corpus_storage = Arc::new(InMemoryStorage::with_estate(Uuid::new_v4())) as Arc<dyn Storage>;
    let backing_token = crate::new_database::new_database(corpus_storage.as_ref());

    let handle = coord
        .provision(
            new_database,
            primary_store,
            primary_storage,
            Some(EstateBackingStorage { storage: corpus_storage, new_database: Some(backing_token) }),
            OwnerCredentials::new("owner"),
            glk_params("SeparateStorageGLK"),
            vec![EmbeddingModelConfig::Deterministic],
        )
        .expect("provision with separate corpus_storage must succeed");

    assert!(coord.has_corpus(&handle), "separate-storage path must wire a Corpus");
    assert!(coord.has_vector_store(&handle), "separate-storage path must wire a VectorStore");
    assert_eq!(coord.mount_state(&handle), Some(EstateMountState::Mounted));
}

/// P03 derivation persistence belongs to the owning Locus estate even when
/// Corpus and VectorStore are provisioned on a separate backing store.
#[test]
// slow: provision seeds hint drawers whose SSC-facts enrichment calls eidetic_lib::lookup, and may wait for the once-per-process FDC load started in the background at estate open (first_capture_warmup.rs).
fn t12c_p03_derivation_schemas_stay_on_primary_estate_storage() {
    let mut coord = EstateCoordinator::new();
    let (new_database, primary_store, primary_storage) = make_stores();
    let corpus_storage = Arc::new(InMemoryStorage::with_estate(Uuid::new_v4())) as Arc<dyn Storage>;
    let backing_token = crate::new_database::new_database(corpus_storage.as_ref());

    let handle = coord
        .provision(
            new_database,
            primary_store,
            Arc::clone(&primary_storage),
            Some(EstateBackingStorage { storage: Arc::clone(&corpus_storage), new_database: Some(backing_token) }),
            OwnerCredentials::new("p03-separate-source-owner"),
            glk_params("P03SeparateSourceStorage"),
            vec![EmbeddingModelConfig::Deterministic],
        )
        .expect("provision separate-storage GLK estate");

    for (schema_id, version) in [("GeniusLocusKitDerivations",
            genius_locus_kit::derivations::DerivationStore::schema_declaration().version), ("LocusKitFactDerivations", 1)] {
        assert_eq!(primary_storage.current_schema_version_for(schema_id).unwrap(), version,
            "P03 acceptance schema {schema_id} must be installed on the canonical source estate");
        assert_eq!(corpus_storage.current_schema_version_for(schema_id).unwrap(), 0,
            "Corpus backing must not own the source-bound P03 schema {schema_id}");
    }
    assert!(coord.has_corpus(&handle));
    assert!(coord.has_vector_store(&handle));
}

/// destroy on a GLK estate provisioned with separate corpus_storage coordinates
/// teardown of the wired sub-stores.
#[test]
// slow: provision seeds hint drawers whose SSC-facts enrichment calls eidetic_lib::lookup, and may wait for the once-per-process FDC load started in the background at estate open (first_capture_warmup.rs).
fn t12b_destroy_glk_with_separate_storage_succeeds() {
    let mut coord = EstateCoordinator::new();
    let (new_database, primary_store, primary_storage) = make_stores();
    let corpus_storage = Arc::new(InMemoryStorage::with_estate(Uuid::new_v4())) as Arc<dyn Storage>;
    let backing_token = crate::new_database::new_database(corpus_storage.as_ref());

    let handle = coord
        .provision(
            new_database,
            primary_store,
            primary_storage,
            Some(EstateBackingStorage { storage: corpus_storage, new_database: Some(backing_token) }),
            OwnerCredentials::new("owner"),
            glk_params("SeparateDestroyGLK"),
            vec![EmbeddingModelConfig::Deterministic],
        )
        .expect("provision");

    coord.destroy(&handle).expect("destroy on separate-storage GLK estate must succeed");
    assert_eq!(coord.open_estate_count(), 0, "registry must be empty after destroy");
    assert!(!coord.has_corpus(&handle), "corpus registration must be cleared");
    assert!(!coord.has_vector_store(&handle), "vector_store registration must be cleared");
}

/// destroy on an already-closed estate still clears any registered sub-stores
/// (the corpus + vector teardown runs even when the estate was already closed).
#[test]
// slow: provision seeds hint drawers whose SSC-facts enrichment calls eidetic_lib::lookup, and may wait for the once-per-process FDC load started in the background at estate open (first_capture_warmup.rs).
fn t12c_destroy_after_manual_close_still_succeeds() {
    let mut coord = EstateCoordinator::new();
    let (new_database, store, storage) = make_stores();
    let handle = coord
        .provision(new_database, store, storage, None, OwnerCredentials::new("owner"), corpus_only_params("CloseFirstCorpus"), vec![EmbeddingModelConfig::Deterministic])
        .expect("provision");

    // Manual close first — drops the registry entry and the corpus registration.
    coord.close(&handle).expect("close");

    // destroy on the already-closed handle must succeed: the registry skip path runs,
    // and the sub-store teardown is a no-op because close already dropped them.
    coord.destroy(&handle).expect("destroy after manual close must succeed");
    assert_eq!(coord.open_estate_count(), 0);
}

// MARK: - Additional lifecycle-coordination tests

/// quiesce/drain on a GLK estate do not disturb sub-store registrations — only
/// destroy tears sub-stores down. Corpus and VectorStore must remain registered
/// across quiesce and drain so scored recall still works after a quiesce.
#[test]
// slow: provision seeds hint drawers whose SSC-facts enrichment calls eidetic_lib::lookup, and may wait for the once-per-process FDC load started in the background at estate open (first_capture_warmup.rs).
fn sub_stores_remain_registered_after_quiesce_and_drain() {
    let mut coord = EstateCoordinator::new();
    let (new_database, store, storage) = make_stores();
    let handle = coord
        .provision(new_database, store, storage, None, OwnerCredentials::new("owner"), glk_params("LifecycleGLK"), vec![EmbeddingModelConfig::Deterministic])
        .expect("provision");

    coord.quiesce(&handle).expect("quiesce");
    assert!(coord.has_corpus(&handle), "corpus must remain registered after quiesce");
    assert!(coord.has_vector_store(&handle), "vector_store must remain registered after quiesce");

    coord.drain(&handle).expect("drain");
    assert!(coord.has_corpus(&handle), "corpus must remain registered after drain");
    assert!(coord.has_vector_store(&handle), "vector_store must remain registered after drain");

    // Only destroy should clear them.
    coord.destroy(&handle).expect("destroy");
    assert!(!coord.has_corpus(&handle), "corpus must be cleared after destroy");
    assert!(!coord.has_vector_store(&handle), "vector_store must be cleared after destroy");
}

/// Two GLK estates are independent: destroying one does not affect the other's
/// sub-store registrations.
#[test]
// slow: provision seeds hint drawers whose SSC-facts enrichment calls eidetic_lib::lookup, and may wait for the once-per-process FDC load started in the background at estate open (first_capture_warmup.rs).
fn destroy_one_estate_does_not_orphan_siblings_sub_stores() {
    let mut coord = EstateCoordinator::new();
    let (t1, s1, stor1) = make_stores();
    let (t2, s2, stor2) = make_stores();

    let h1 = coord
        .provision(t1, s1, stor1, None, OwnerCredentials::new("owner"), glk_params("Estate1"), vec![EmbeddingModelConfig::Deterministic])
        .expect("provision estate 1");
    let h2 = coord
        .provision(t2, s2, stor2, None, OwnerCredentials::new("owner"), glk_params("Estate2"), vec![EmbeddingModelConfig::Deterministic])
        .expect("provision estate 2");

    coord.destroy(&h1).expect("destroy estate 1");

    // Estate 2 must still have its sub-stores registered — destroy is per-handle, not global.
    assert!(!coord.has_corpus(&h1), "estate 1 corpus must be cleared");
    assert!(!coord.has_vector_store(&h1), "estate 1 vector_store must be cleared");
    assert!(coord.has_corpus(&h2), "estate 2 corpus must remain registered");
    assert!(coord.has_vector_store(&h2), "estate 2 vector_store must remain registered");
    assert_eq!(coord.open_estate_count(), 1, "only estate 1 was destroyed");
}
