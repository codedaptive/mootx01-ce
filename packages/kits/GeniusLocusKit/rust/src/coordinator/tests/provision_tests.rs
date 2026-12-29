// codechi:test rit
//! Estate provisioning: handles, manifest profile, zoom window and refusals.
use super::*;
use super::support::*;

// -----------------------------------------------------------------
// Provision tests (the quiesce / drain / destroy tests are in
// tests/provision_lifecycle.rs)
// -----------------------------------------------------------------

// provision(.glk) returns a valid handle and sets mount state to Mounted.
#[test]
// slow: provision seeds hint drawers whose SSC-facts enrichment calls eidetic_lib::lookup and may wait for the once-per-process FDC load started in the background at estate open (first_capture_warmup.rs).
fn pr1_provision_glk_returns_handle_and_mounted_state() {
    let mut coord = EstateCoordinator::new();
    let (new_database, store, storage) = make_provision_stores();
    let params = glk_params("TestGLK");

    let handle = coord
        .provision(new_database, store, storage, None, OwnerCredentials::new("owner"), params, vec![EmbeddingModelConfig::Deterministic])
        .expect("provision should succeed");

    assert_eq!(coord.open_estate_count(), 1);
    assert_eq!(coord.mount_state(&handle), Some(EstateMountState::Mounted));
}

// F3: provision(.glk) registers Corpus's SINGLE shared VectorStore for the
// scored-recall lane — not a second VectorStore over the same vectors table.
#[test]
// slow: provision seeds hint drawers whose SSC-facts enrichment calls eidetic_lib::lookup and may wait for the once-per-process FDC load started in the background at estate open (first_capture_warmup.rs).
fn pr_provision_glk_unifies_vector_store_with_corpus() {
    let mut coord = EstateCoordinator::new();
    let (new_database, store, storage) = make_provision_stores();
    let params = glk_params("UnifyTest");

    let handle = coord
        .provision(new_database, store, storage, None, OwnerCredentials::new("owner"), params, vec![EmbeddingModelConfig::Deterministic])
        .expect("provision should succeed");

    let registered = coord.vector_store_for(&handle).expect("vector store registered");
    let corpus = coord.corpus_for(&handle).expect("corpus registered");
    let shared = corpus.shared_vector_store();
    assert!(
        Arc::ptr_eq(&registered, &shared),
        "GLK scored-recall VectorStore must be Corpus's shared instance, not a duplicate"
    );
}

// provision stores the kind-prefixed framework_profile in the manifest.
#[test]
// slow: provision seeds hint drawers whose SSC-facts enrichment calls eidetic_lib::lookup and may wait for the once-per-process FDC load started in the background at estate open (first_capture_warmup.rs).
fn pr2_provision_glk_stores_kind_prefixed_profile() {
    let mut coord = EstateCoordinator::new();
    let (new_database, store, storage) = make_provision_stores();
    let params = EstateProvisionParams {
        estate_name: "ProfileTest".to_string(),
        kind: EstateKind::Glk,
        zoom_window_low: 0,
        zoom_window_high: 5,
        framework_profile: "KnowledgeWork".to_string(),
        sync_mode: SyncMode::None,
        lifetime: EstateLifetime::Durable,
    };

    let handle = coord
        .provision(new_database, store, storage, None, OwnerCredentials::new("owner"), params, vec![EmbeddingModelConfig::Deterministic])
        .expect("provision should succeed");

    let estate = coord.estate_for(&handle).expect("estate must be open");
    let manifest = estate.manifest().expect("manifest must be readable");
    assert_eq!(
        manifest.framework_profile, "GLK:KnowledgeWork",
        "provision must store kind-prefixed profile in the manifest"
    );
}

// provision stores zoom_window_low and zoom_window_high.
#[test]
fn pr3_provision_stores_zoom_window() {
    let mut coord = EstateCoordinator::new();
    let (new_database, store, storage) = make_provision_stores();
    let params = EstateProvisionParams {
        estate_name: "ZoomTest".to_string(),
        kind: EstateKind::LocusOnly,
        zoom_window_low: 3,
        zoom_window_high: 12,
        framework_profile: "ZoomProfile".to_string(),
        sync_mode: SyncMode::None,
        lifetime: EstateLifetime::Durable,
    };

    let handle = coord
        .provision(new_database, store, storage, None, OwnerCredentials::new("owner"), params, vec![EmbeddingModelConfig::Deterministic])
        .expect("provision should succeed");

    // The handle carries the zoom window from the manifest.
    assert_eq!(handle.zoom_window_low, 3);
    assert_eq!(handle.zoom_window_high, 12);
}

// Re-provisioning the same store is refused (S-234 R-3): provisioning is creation
// only, and the source already holds an estate.
#[test]
// slow: provision seeds hint drawers whose SSC-facts enrichment calls eidetic_lib::lookup and may wait for the once-per-process FDC load started in the background at estate open (first_capture_warmup.rs).
fn pr4_reprovision_same_store_is_refused_as_not_new() {
    use persistence_kit::inmemory::InMemoryStorage;
    let mut coord = EstateCoordinator::new();
    // Shared storage: both provisions use the same InMemoryStorage, so the
    // second call finds the first estate's stamp on its source and is refused.
    let shared_storage = Arc::new(InMemoryStorage::with_estate(uuid::Uuid::new_v4()));
    let new_database = new_database_token(shared_storage.as_ref());
    // The second token is minted from an unrelated new storage: the stamp
    // read comes before the identity check, so the stamped source is what
    // refuses it.
    let elsewhere = InMemoryStorage::with_estate(uuid::Uuid::new_v4());
    let second_token = new_database_token(&elsewhere);
    let store1 = Arc::new(
        InMemoryDrawerStore::with_storage(Arc::clone(&shared_storage), NOW, None).unwrap()
    ) as Arc<dyn DrawerStore>;
    let store2 = Arc::new(
        InMemoryDrawerStore::with_storage(Arc::clone(&shared_storage), NOW, None).unwrap()
    ) as Arc<dyn DrawerStore>;
    let stor1 = Arc::clone(&shared_storage) as Arc<dyn Storage>;
    let stor2 = Arc::clone(&shared_storage) as Arc<dyn Storage>;
    let params = glk_params("DupeTest");

    coord
        .provision(new_database, store1, stor1, None, OwnerCredentials::new("owner"), params.clone(), vec![EmbeddingModelConfig::Deterministic])
        .expect("first provision should succeed");

    let err = coord
        .provision(second_token, store2, stor2, None, OwnerCredentials::new("owner"), params, vec![EmbeddingModelConfig::Deterministic])
        .expect_err("second provision on same store must fail");

    assert!(
        matches!(&err, GeniusLocusKitError::UnderlyingEstateFailure { reason } if reason.contains("source database is not new")),
        "expected the R-3 refusal (source database is not new), got {:?}",
        err
    );
}

// provision with empty estate name raises InvalidManifest.
#[test]
fn pr5_provision_empty_name_raises_invalid_manifest() {
    let mut coord = EstateCoordinator::new();
    let (new_database, store, storage) = make_provision_stores();
    let params = EstateProvisionParams {
        estate_name: String::new(),
        kind: EstateKind::Glk,
        zoom_window_low: 0,
        zoom_window_high: 5,
        framework_profile: "P".to_string(),
        sync_mode: SyncMode::None,
        lifetime: EstateLifetime::Durable,
    };

    let err = coord
        .provision(new_database, store, storage, None, OwnerCredentials::new("owner"), params, vec![EmbeddingModelConfig::Deterministic])
        .expect_err("empty name must fail");

    assert!(
        matches!(&err, GeniusLocusKitError::InvalidManifest { key, .. } if key == "estate_name"),
        "expected InvalidManifest(estate_name), got {:?}",
        err
    );
}

// provision with inverted zoom window raises InvalidManifest.
#[test]
fn pr6_provision_inverted_zoom_window_raises_invalid_manifest() {
    let mut coord = EstateCoordinator::new();
    let (new_database, store, storage) = make_provision_stores();
    let params = EstateProvisionParams {
        estate_name: "InvertedWindow".to_string(),
        kind: EstateKind::Glk,
        zoom_window_low: 10,
        zoom_window_high: 3, // inverted
        framework_profile: "P".to_string(),
        sync_mode: SyncMode::None,
        lifetime: EstateLifetime::Durable,
    };

    let err = coord
        .provision(new_database, store, storage, None, OwnerCredentials::new("owner"), params, vec![EmbeddingModelConfig::Deterministic])
        .expect_err("inverted zoom window must fail");

    assert!(
        matches!(&err, GeniusLocusKitError::InvalidManifest { key, .. } if key == "zoom_window"),
        "expected InvalidManifest(zoom_window), got {:?}",
        err
    );
}

// freshly provisioned estate is in Mounted state.
#[test]
// slow: provision seeds hint drawers whose SSC-facts enrichment calls eidetic_lib::lookup and may wait for the once-per-process FDC load started in the background at estate open (first_capture_warmup.rs).
fn pr7_fresh_provisioned_estate_is_mounted() {
    let mut coord = EstateCoordinator::new();
    let (new_database, store, storage) = make_provision_stores();
    let handle = coord
        .provision(new_database, store, storage, None, OwnerCredentials::new("owner"), glk_params("GLK1"), vec![EmbeddingModelConfig::Deterministic])
        .expect("provision");
    assert_eq!(coord.mount_state(&handle), Some(EstateMountState::Mounted));
}

// CorpusOnly kind stores CorpusOnly-prefixed profile.
#[test]
// slow: provision seeds hint drawers whose SSC-facts enrichment calls eidetic_lib::lookup and may wait for the once-per-process FDC load started in the background at estate open (first_capture_warmup.rs).
fn pr15_corpus_only_stores_corpus_only_prefix() {
    let mut coord = EstateCoordinator::new();
    let (new_database, store, storage) = make_provision_stores();
    let params = EstateProvisionParams {
        estate_name: "CorpusOnlyEstate".to_string(),
        kind: EstateKind::CorpusOnly,
        zoom_window_low: 2,
        zoom_window_high: 8,
        framework_profile: "CorpusTest".to_string(),
        sync_mode: SyncMode::None,
        lifetime: EstateLifetime::Durable,
    };

    let handle = coord
        .provision(new_database, store, storage, None, OwnerCredentials::new("owner"), params, vec![EmbeddingModelConfig::Deterministic])
        .expect("provision");

    let estate = coord.estate_for(&handle).expect("estate");
    let manifest = estate.manifest().expect("manifest");
    assert_eq!(
        manifest.framework_profile, "CorpusOnly:CorpusTest",
        "CorpusOnly provision must store CorpusOnly-prefixed profile"
    );
}

// LocusOnly kind stores LocusOnly-prefixed profile.
#[test]
fn pr16_locus_only_stores_locus_only_prefix() {
    let mut coord = EstateCoordinator::new();
    let (new_database, store, storage) = make_provision_stores();
    let params = locus_only_params("LocusOnlyEstate");

    let handle = coord
        .provision(new_database, store, storage, None, OwnerCredentials::new("owner"), params, vec![EmbeddingModelConfig::Deterministic])
        .expect("provision");

    let estate = coord.estate_for(&handle).expect("estate");
    let manifest = estate.manifest().expect("manifest");
    assert_eq!(
        manifest.framework_profile, "LocusOnly:MinimalProfile",
        "LocusOnly provision must store LocusOnly-prefixed profile"
    );
}

// mount_state for a handle that was never registered returns None.
#[test]
fn pr17_mount_state_for_unregistered_handle_is_none() {
    let coord = EstateCoordinator::new();
    // A handle this coordinator never registered.
    let dummy_handle = EstateHandle::new(
        [0u8; 16],
        0,
        1,
    ).expect("dummy handle");
    assert_eq!(coord.mount_state(&dummy_handle), None);
}
