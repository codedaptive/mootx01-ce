// codechi:test rit
use std::sync::Arc;
use corpus_kit::corpus::EmbeddingModelConfig;
use genius_locus_kit::coordinator::{EstateCoordinator, EstateMountState, GeniusLocusKitError};
use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
use locus_kit::estate_types::OwnerCredentials;
use persistence_kit::inmemory::InMemoryStorage;
use persistence_kit::storage::Storage;
use uuid::Uuid;

use super::support::{NOW, token, make_stores, glk_params};

// MARK: - T4: Idempotent create

/// Re-provisioning the same storage is refused (S-234 R-3): provisioning is creation
/// only, and the second call finds the first estate's stamp on its source.
/// The refusal comes before any write.
#[test]
// slow: provision seeds hint drawers whose SSC-facts enrichment calls eidetic_lib::lookup, and may wait for the once-per-process FDC load started in the background at estate open (first_capture_warmup.rs).
fn t4a_reprovision_same_storage_is_refused_as_not_new() {
    let mut coord = EstateCoordinator::new();
    // Shared InMemoryStorage: both provisions use the same source.
    let shared = Arc::new(InMemoryStorage::with_estate(Uuid::new_v4()));
    let first_token = token(shared.as_ref());
    // The second token comes from an unrelated new storage: the stamp read
    // comes before the identity check, so the stamped source is what refuses it.
    let second_token = token(&InMemoryStorage::with_estate(Uuid::new_v4()));
    let store1 = Arc::new(
        InMemoryDrawerStore::with_storage(Arc::clone(&shared), NOW, None).unwrap()
    ) as Arc<dyn DrawerStore>;
    let store2 = Arc::new(
        InMemoryDrawerStore::with_storage(Arc::clone(&shared), NOW, None).unwrap()
    ) as Arc<dyn DrawerStore>;
    let stor1 = Arc::clone(&shared) as Arc<dyn Storage>;
    let stor2 = Arc::clone(&shared) as Arc<dyn Storage>;

    // First provision succeeds.
    coord
        .provision(first_token, store1, stor1, None, OwnerCredentials::new("owner"), glk_params("DupeTest"), vec![EmbeddingModelConfig::Deterministic])
        .expect("first provision should succeed");

    // Second provision on the same underlying storage is refused: not new.
    let err = coord
        .provision(second_token, store2, stor2, None, OwnerCredentials::new("owner"), glk_params("DupeTest"), vec![EmbeddingModelConfig::Deterministic])
        .expect_err("second provision on same storage must fail");

    assert!(
        matches!(&err, GeniusLocusKitError::UnderlyingEstateFailure { reason } if reason.contains("source database is not new")),
        "expected the R-3 refusal (source database is not new), got {:?}",
        err
    );
    assert_eq!(coord.open_estate_count(), 1, "the refused provision registers nothing");
}

/// Provisioning distinct storages succeeds for both — distinct UUIDs issued.
// slow: DEFAULT_WINGS requires seven indexed hint drawers per GLK provision; distinct-storage registration requires two provisions.
#[test]
fn t4b_provisioning_distinct_storages_succeeds() {
    let mut coord = EstateCoordinator::new();
    let (t1, s1, stor1) = make_stores();
    let (t2, s2, stor2) = make_stores();

    let h1 = coord
        .provision(t1, s1, stor1, None, OwnerCredentials::new("owner"), glk_params("Estate1"), vec![EmbeddingModelConfig::Deterministic])
        .expect("first provision");
    let h2 = coord
        .provision(t2, s2, stor2, None, OwnerCredentials::new("owner"), glk_params("Estate2"), vec![EmbeddingModelConfig::Deterministic])
        .expect("second provision");

    assert_ne!(h1.estate_uuid, h2.estate_uuid, "distinct storages produce distinct UUIDs");
    assert_eq!(coord.open_estate_count(), 2, "both estates must be registered");
}

// MARK: - T5: mountState

/// Freshly provisioned estate is in Mounted state.
#[test]
fn t5_fresh_provisioned_estate_is_mounted() {
    let mut coord = EstateCoordinator::new();
    let (new_database, store, storage) = make_stores();
    let handle = coord
        .provision(new_database, store, storage, None, OwnerCredentials::new("owner"), glk_params("GLK1"), vec![EmbeddingModelConfig::Deterministic])
        .expect("provision");

    assert_eq!(
        coord.mount_state(&handle),
        Some(EstateMountState::Mounted),
        "freshly provisioned estate must be Mounted"
    );
}

// MARK: - T6: quiesce

/// quiesce transitions Mounted → Quiesced.
#[test]
fn t6a_quiesce_transitions_mounted_to_quiesced() {
    let mut coord = EstateCoordinator::new();
    let (new_database, store, storage) = make_stores();
    let handle = coord
        .provision(new_database, store, storage, None, OwnerCredentials::new("owner"), glk_params("Q1"), vec![EmbeddingModelConfig::Deterministic])
        .expect("provision");

    coord.quiesce(&handle).expect("quiesce must succeed");
    assert_eq!(
        coord.mount_state(&handle),
        Some(EstateMountState::Quiesced),
        "quiesce must transition to Quiesced"
    );
}

/// quiesce is idempotent on an already-quiesced estate.
#[test]
fn t6b_quiesce_is_idempotent_on_already_quiesced_estate() {
    let mut coord = EstateCoordinator::new();
    let (new_database, store, storage) = make_stores();
    let handle = coord
        .provision(new_database, store, storage, None, OwnerCredentials::new("owner"), glk_params("Q2"), vec![EmbeddingModelConfig::Deterministic])
        .expect("provision");

    coord.quiesce(&handle).expect("first quiesce");
    coord.quiesce(&handle).expect("second quiesce must be idempotent — must not fail");
    assert_eq!(coord.mount_state(&handle), Some(EstateMountState::Quiesced));
}

// MARK: - T7: drain

/// drain transitions to Quiesced (via Draining) and the coordinator is synchronous.
#[test]
fn t7_drain_transitions_to_quiesced() {
    let mut coord = EstateCoordinator::new();
    let (new_database, store, storage) = make_stores();
    let handle = coord
        .provision(new_database, store, storage, None, OwnerCredentials::new("owner"), glk_params("D1"), vec![EmbeddingModelConfig::Deterministic])
        .expect("provision");

    coord.drain(&handle).expect("drain must succeed");
    assert_eq!(
        coord.mount_state(&handle),
        Some(EstateMountState::Quiesced),
        "drain must complete with Quiesced state (synchronous coordinator)"
    );
}
