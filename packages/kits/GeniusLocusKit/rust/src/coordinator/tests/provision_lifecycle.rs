// codechi:test rit
//! Quiesce, drain and destroy of a provisioned estate.
use super::*;
use super::support::*;

// quiesce transitions mounted → quiesced.
#[test]
// slow: provision seeds hint drawers whose SSC-facts enrichment calls eidetic_lib::lookup and may wait for the once-per-process FDC load started in the background at estate open (first_capture_warmup.rs).
fn pr8_quiesce_transitions_mounted_to_quiesced() {
    let mut coord = EstateCoordinator::new();
    let (new_database, store, storage) = make_provision_stores();
    let handle = coord
        .provision(new_database, store, storage, None, OwnerCredentials::new("owner"), glk_params("Q1"), vec![EmbeddingModelConfig::Deterministic])
        .expect("provision");

    coord.quiesce(&handle).expect("quiesce must succeed");
    assert_eq!(coord.mount_state(&handle), Some(EstateMountState::Quiesced));
}

// quiesce is idempotent on an already-quiesced estate.
#[test]
// slow: provision seeds hint drawers whose SSC-facts enrichment calls eidetic_lib::lookup and may wait for the once-per-process FDC load started in the background at estate open (first_capture_warmup.rs).
fn pr9_quiesce_is_idempotent() {
    let mut coord = EstateCoordinator::new();
    let (new_database, store, storage) = make_provision_stores();
    let handle = coord
        .provision(new_database, store, storage, None, OwnerCredentials::new("owner"), glk_params("Q2"), vec![EmbeddingModelConfig::Deterministic])
        .expect("provision");

    coord.quiesce(&handle).expect("first quiesce");
    coord.quiesce(&handle).expect("second quiesce must be idempotent");
    assert_eq!(coord.mount_state(&handle), Some(EstateMountState::Quiesced));
}

// drain transitions to quiesced.
#[test]
// slow: provision seeds hint drawers whose SSC-facts enrichment calls eidetic_lib::lookup and may wait for the once-per-process FDC load started in the background at estate open (first_capture_warmup.rs).
fn pr10_drain_transitions_to_quiesced() {
    let mut coord = EstateCoordinator::new();
    let (new_database, store, storage) = make_provision_stores();
    let handle = coord
        .provision(new_database, store, storage, None, OwnerCredentials::new("owner"), glk_params("D1"), vec![EmbeddingModelConfig::Deterministic])
        .expect("provision");

    coord.drain(&handle).expect("drain must succeed");
    assert_eq!(coord.mount_state(&handle), Some(EstateMountState::Quiesced),
        "drain must complete with Quiesced state");
}

// destroy removes the estate from the registry.
#[test]
fn pr11_destroy_removes_estate_from_registry() {
    let mut coord = EstateCoordinator::new();
    let (new_database, store, storage) = make_provision_stores();
    let handle = coord
        .provision(new_database, store, storage, None, OwnerCredentials::new("owner"), locus_only_params("L1"), vec![EmbeddingModelConfig::Deterministic])
        .expect("provision");

    assert_eq!(coord.open_estate_count(), 1);
    coord.destroy(&handle).expect("destroy must succeed");
    assert_eq!(coord.open_estate_count(), 0);
    assert_eq!(coord.mount_state(&handle), None,
        "destroyed estate must have nil mount state");
}

// quiesce on closed handle raises EstateNotOpen.
#[test]
fn pr12_quiesce_on_closed_handle_raises_estate_not_open() {
    let mut coord = EstateCoordinator::new();
    let (new_database, store, storage) = make_provision_stores();
    let handle = coord
        .provision(new_database, store, storage, None, OwnerCredentials::new("owner"), locus_only_params("L2"), vec![EmbeddingModelConfig::Deterministic])
        .expect("provision");

    coord.close(&handle).expect("close");
    let err = coord.quiesce(&handle).expect_err("quiesce on closed handle must fail");
    assert!(
        matches!(err, GeniusLocusKitError::EstateNotOpen { .. }),
        "expected EstateNotOpen, got {:?}",
        err
    );
}

// drain on closed handle raises EstateNotOpen.
#[test]
fn pr13_drain_on_closed_handle_raises_estate_not_open() {
    let mut coord = EstateCoordinator::new();
    let (new_database, store, storage) = make_provision_stores();
    let handle = coord
        .provision(new_database, store, storage, None, OwnerCredentials::new("owner"), locus_only_params("L3"), vec![EmbeddingModelConfig::Deterministic])
        .expect("provision");

    coord.close(&handle).expect("close");
    let err = coord.drain(&handle).expect_err("drain on closed handle must fail");
    assert!(
        matches!(err, GeniusLocusKitError::EstateNotOpen { .. }),
        "expected EstateNotOpen, got {:?}",
        err
    );
}

// destroy after manual close succeeds (no double-close error).
#[test]
fn pr14_destroy_after_close_succeeds() {
    let mut coord = EstateCoordinator::new();
    let (new_database, store, storage) = make_provision_stores();
    let handle = coord
        .provision(new_database, store, storage, None, OwnerCredentials::new("owner"), locus_only_params("L4"), vec![EmbeddingModelConfig::Deterministic])
        .expect("provision");

    coord.close(&handle).expect("close");
    // destroy on an already-closed handle — the registry check skips close().
    coord.destroy(&handle).expect("destroy after close must succeed");
    assert_eq!(coord.open_estate_count(), 0);
}
