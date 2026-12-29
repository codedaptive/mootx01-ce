// codechi:test rit
use std::sync::Arc;
use crate::scratch::ScratchDir;
use corpus_kit::corpus::EmbeddingModelConfig;
use genius_locus_kit::coordinator::{EstateCoordinator, EstateMountState};
use genius_locus_kit::estate_database_classifier::sqlite_file;
use genius_locus_kit::{EstateBackingStorage, NewEstateDatabase};
use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_sqlite::SqliteDrawerStore;
use locus_kit::estate_types::OwnerCredentials;
use persistence_kit::inmemory::InMemoryStorage;
use persistence_kit::storage::Storage;
use persistence_kit::{BackendConfiguration, EstateConfiguration, SqliteStorage};
use uuid::Uuid;

use super::support::{NOW, glk_params, corpus_only_params};

// MARK: - T13: provision(Glk) on SQLite file backend — regression guard
//
// This mirrors the Swift `EstateProvisionSQLiteTests.provisionGLKOnSQLiteSucceedsAndEstateIsUsable`
// test. SqliteStorage::migrate calls apply_schema, which always creates the declared
// tables, so `no such table: chunks` cannot arise on this path; the parity test keeps
// the four-way conformance gate honest and catches any regression in the Rust SQLite
// path.
//
// Helpers follow the hydrate_parity/support.rs pattern: SqliteDrawerStore::from_path for
// the estate, a second SqliteStorage for Corpus/VectorStore, each in a scratch
// directory removed when the test ends, pass or fail.

/// Build a SQLite estate store in its own scratch directory. The test holds the
/// returned guard for its whole body. The classifier's token is taken on the
/// absent file, before the store creates it.
fn make_sqlite_drawer_store() -> (NewEstateDatabase, SqliteDrawerStore, ScratchDir) {
    let scratch = ScratchDir::new("provision-sqlite");
    let path = scratch.join("estate.sqlite");
    let new_database = sqlite_file(&path)
        .expect("classify the estate path")
        .expect("an absent estate file is new");
    let store = SqliteDrawerStore::from_path(
        path.to_string_lossy().as_ref(),
        NOW,
        None,
        5.0,
    )
    .expect("SqliteDrawerStore::from_path must succeed");
    (new_database, store, scratch)
}

/// Build a new SqliteStorage in its own scratch directory for Corpus/VectorStore,
/// with the token `sqlite_file` minted for the absent path before the storage
/// was built. The test holds the returned guard for its whole body.
fn make_sqlite_corpus_storage() -> (EstateBackingStorage, ScratchDir) {
    let scratch = ScratchDir::new("provision-corpus");
    let path = scratch.join("corpus.sqlite");
    let new_database = sqlite_file(&path)
        .expect("classify the backing path")
        .expect("an absent backing file is new");
    let config = EstateConfiguration::new(
        Uuid::new_v4(),
        BackendConfiguration::Sqlite {
            path: path.to_string_lossy().into_owned(),
            busy_timeout_secs: 5.0,
        },
    );
    let storage = SqliteStorage::new(config).expect("SqliteStorage::new must succeed");
    (EstateBackingStorage { storage: Arc::new(storage), new_database: Some(new_database) }, scratch)
}

/// T13a — provision(.glk) on a SQLite file backend succeeds.
///
/// Corpus open migrates the bundle-store schema on a fresh file and then reads all
/// chunks, which fails with `no such table: chunks` unless migrate creates tables.
/// The Rust `SqliteStorage::migrate` always calls `apply_schema` (which creates
/// tables); this test holds parity with the Swift guard and catches regressions.
#[test]
// slow: provision seeds hint drawers whose SSC-facts enrichment calls eidetic_lib::lookup, and may wait for the once-per-process FDC load started in the background at estate open (first_capture_warmup.rs).
fn t13a_provision_glk_on_sqlite_backend_succeeds() {
    let (new_database, drawer_store, _estate_dir) = make_sqlite_drawer_store();
    let (corpus_storage, _corpus_dir) = make_sqlite_corpus_storage();

    let mut coord = EstateCoordinator::new().with_identity_folder(_estate_dir.join("identity"));
    let store = Arc::new(drawer_store) as Arc<dyn DrawerStore>;
    // Pass corpus_storage separately so Corpus/VectorStore use the dedicated SQLite file.
    // The estate's primary storage is derived from the DrawerStore's internal storage handle;
    // we pass InMemoryStorage as the unused `storage` parameter (the coordinator uses the
    // storage only for sub-store wiring when corpus_storage is None — here it is not None).
    let primary_storage = Arc::new(InMemoryStorage::with_estate(Uuid::new_v4())) as Arc<dyn Storage>;

    let handle = coord
        .provision(
            new_database,
            store,
            primary_storage,
            Some(corpus_storage),
            OwnerCredentials::new("sqlite-provision-test"),
            glk_params("SQLiteGLKEstate"),
            vec![EmbeddingModelConfig::Deterministic],
        )
        .expect("provision(Glk) on SQLite backend must not fail — no such table: chunks regression guard");

    // Sub-stores must be wired.
    assert!(coord.has_corpus(&handle), "provision(Glk) on SQLite must wire a Corpus");
    assert!(coord.has_vector_store(&handle), "provision(Glk) on SQLite must wire a VectorStore");
    assert_eq!(
        coord.mount_state(&handle),
        Some(EstateMountState::Mounted),
        "SQLite-backed estate must be Mounted after provision"
    );

    // Lifecycle round-trip: quiesce → destroy cleans registry.
    coord.quiesce(&handle).expect("quiesce must succeed");
    coord.destroy(&handle).expect("destroy must succeed");
    assert_eq!(coord.open_estate_count(), 0, "registry must be empty after destroy");
    assert!(!coord.has_corpus(&handle), "corpus registration must be cleared after destroy");
    assert!(!coord.has_vector_store(&handle), "vector_store registration must be cleared after destroy");
}

/// T13b — provision(.corpusOnly) on a SQLite file backend succeeds.
#[test]
// slow: provision seeds hint drawers whose SSC-facts enrichment calls eidetic_lib::lookup, and may wait for the once-per-process FDC load started in the background at estate open (first_capture_warmup.rs).
fn t13b_provision_corpus_only_on_sqlite_backend_succeeds() {
    let (new_database, drawer_store, _estate_dir) = make_sqlite_drawer_store();
    let (corpus_storage, _corpus_dir) = make_sqlite_corpus_storage();

    let mut coord = EstateCoordinator::new().with_identity_folder(_estate_dir.join("identity"));
    let store = Arc::new(drawer_store) as Arc<dyn DrawerStore>;
    let primary_storage = Arc::new(InMemoryStorage::with_estate(Uuid::new_v4())) as Arc<dyn Storage>;

    let handle = coord
        .provision(
            new_database,
            store,
            primary_storage,
            Some(corpus_storage),
            OwnerCredentials::new("sqlite-corpus-only-test"),
            corpus_only_params("SQLiteCorpusOnlyEstate"),
            vec![EmbeddingModelConfig::Deterministic],
        )
        .expect("provision(CorpusOnly) on SQLite backend must succeed");

    // Corpus wired; no standalone VectorStore for CorpusOnly estates.
    assert!(coord.has_corpus(&handle), "provision(CorpusOnly) on SQLite must wire a Corpus");
    assert!(!coord.has_vector_store(&handle), "provision(CorpusOnly) on SQLite must NOT wire a standalone VectorStore");

    coord.destroy(&handle).expect("destroy must succeed");
    assert_eq!(coord.open_estate_count(), 0);
}
