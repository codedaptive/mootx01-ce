// codechi:test rit
use corpus_kit::corpus::EmbeddingModelConfig;
use genius_locus_kit::coordinator::{EstateCoordinator, GeniusLocusKitError};
use locus_kit::estate_types::OwnerCredentials;

use super::support::{make_stores, glk_params, locus_only_params};

// MARK: - T8: destroy(Glk) — lifecycle coordination

/// destroy(Glk) closes the estate and removes it from the registry.
/// The coordinator tears down the Corpus and VectorStore sub-stores
/// via `destroy_recall_index` and `destroy_all_vectors` before releasing
/// the registry entries — no orphan sub-store is left registered.
#[test]
fn t8a_destroy_glk_closes_estate_and_clears_registry() {
    let mut coord = EstateCoordinator::new();
    let (new_database, store, storage) = make_stores();

    let handle = coord
        .provision(new_database, store, storage, None, OwnerCredentials::new("owner"), glk_params("DestroyGLK"), vec![EmbeddingModelConfig::Deterministic])
        .expect("provision");

    // Verify estate is open and sub-stores are wired.
    assert_eq!(coord.open_estate_count(), 1);
    assert!(coord.has_corpus(&handle), "corpus must be wired before destroy");
    assert!(coord.has_vector_store(&handle), "vector_store must be wired before destroy");

    coord.destroy(&handle).expect("destroy must succeed");

    // Registry entry is gone.
    assert_eq!(coord.open_estate_count(), 0, "destroy must remove the estate from the registry");
    // Mount state is cleaned up.
    assert_eq!(coord.mount_state(&handle), None, "destroy must clear mount state");
    // Sub-store registrations are dropped (no orphan entries).
    assert!(!coord.has_corpus(&handle), "destroy must remove corpus registration");
    assert!(!coord.has_vector_store(&handle), "destroy must remove vector_store registration");
}

/// destroy(Glk) must still succeed after quiesce + drain.
/// This is the normal admin-plane teardown sequence: quiesce → drain → destroy.
// slow: DEFAULT_WINGS requires seven indexed hint drawers in the GLK estate whose wired stores this lifecycle sequence destroys.
#[test]
fn t8b_destroy_after_quiesce_and_drain_succeeds() {
    let mut coord = EstateCoordinator::new();
    let (new_database, store, storage) = make_stores();

    let handle = coord
        .provision(new_database, store, storage, None, OwnerCredentials::new("owner"), glk_params("QDDestroyGLK"), vec![EmbeddingModelConfig::Deterministic])
        .expect("provision");

    // Normal admin-plane sequence.
    coord.quiesce(&handle).expect("quiesce");
    coord.drain(&handle).expect("drain");
    coord.destroy(&handle).expect("destroy after quiesce+drain must succeed");

    assert_eq!(coord.open_estate_count(), 0);
}

// MARK: - T9: destroy(LocusOnly) — no sub-store teardown needed

/// destroy(LocusOnly) succeeds without sub-store teardown — no Corpus or VectorStore
/// was wired, so neither destroy_recall_index nor destroy_all_vectors is called.
#[test]
fn t9_destroy_locus_only_succeeds_without_sub_stores() {
    let mut coord = EstateCoordinator::new();
    let (new_database, store, storage) = make_stores();

    let handle = coord
        .provision(new_database, store, storage, None, OwnerCredentials::new("owner"), locus_only_params("DestroyLocusOnly"), vec![EmbeddingModelConfig::Deterministic])
        .expect("provision");

    // No sub-stores wired.
    assert!(!coord.has_corpus(&handle));
    assert!(!coord.has_vector_store(&handle));

    // Must not throw — no sub-store teardown code paths exercised.
    coord.destroy(&handle).expect("destroy(LocusOnly) must succeed without sub-stores");
    assert_eq!(coord.open_estate_count(), 0);
}

// MARK: - T10: quiesce stale handle

/// quiesce on a closed handle raises EstateNotOpen.
#[test]
fn t10_quiesce_on_stale_handle_raises_estate_not_open() {
    let mut coord = EstateCoordinator::new();
    let (new_database, store, storage) = make_stores();
    let handle = coord
        .provision(new_database, store, storage, None, OwnerCredentials::new("owner"), locus_only_params("QuiesceStale"), vec![EmbeddingModelConfig::Deterministic])
        .expect("provision");

    coord.close(&handle).expect("close");

    let err = coord.quiesce(&handle).expect_err("quiesce on stale handle must fail");
    assert!(
        matches!(err, GeniusLocusKitError::EstateNotOpen { .. }),
        "expected EstateNotOpen, got {:?}",
        err
    );
}

// MARK: - T11: drain stale handle

/// drain on a closed handle raises EstateNotOpen.
#[test]
fn t11_drain_on_stale_handle_raises_estate_not_open() {
    let mut coord = EstateCoordinator::new();
    let (new_database, store, storage) = make_stores();
    let handle = coord
        .provision(new_database, store, storage, None, OwnerCredentials::new("owner"), locus_only_params("DrainStale"), vec![EmbeddingModelConfig::Deterministic])
        .expect("provision");

    coord.close(&handle).expect("close");

    let err = coord.drain(&handle).expect_err("drain on stale handle must fail");
    assert!(
        matches!(err, GeniusLocusKitError::EstateNotOpen { .. }),
        "expected EstateNotOpen, got {:?}",
        err
    );
}
