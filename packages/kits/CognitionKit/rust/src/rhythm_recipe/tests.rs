// codechi:test rit
use super::*;

// CK-RH-1 (Rust): recipe output equals direct lens call on same shaped input.
#[test]
fn ck_rh1_matches_direct_lens_call() {
    // Alternating true/false series — creates periodic signal.
    let buckets: Vec<bool> = (0..16).map(|i| i % 2 == 0).collect();
    let bucket_duration_seconds = 64.0;
    let top_k = 3;

    let expected = rhythm(&buckets, bucket_duration_seconds, top_k);
    let out = run_rhythm(&buckets, bucket_duration_seconds, top_k);

    assert_eq!(out.periods, expected,
        "run_rhythm must equal the direct lens call");
    assert_eq!(out.bucket_count, 16);
}

// CK-RH-2 (Rust): all-false series yields empty period list (B-8).
#[test]
fn ck_rh2_all_false_is_guarded() {
    let buckets = vec![false; 8];
    let out = run_rhythm(&buckets, 3600.0, 3);
    assert!(out.periods.is_empty(),
        "all-constant series carries no frequency information");
}

// CK-RH-3 (Rust): top_k = 0 yields empty period list (B-8).
#[test]
fn ck_rh3_top_k_zero_is_guarded() {
    let buckets: Vec<bool> = (0..8).map(|i| i % 2 == 0).collect();
    let out = run_rhythm(&buckets, 60.0, 0);
    assert!(out.periods.is_empty());
}

// CK-RH-4 (Rust): run_rhythm_from_estate on an InMemory estate returns the
// same result as run_rhythm on an equivalent slice. Verifies the GLK layer
// plumbing (B-1).
#[test]
fn ck_rh4_from_estate_matches_direct_call() {
    use std::sync::Arc;
    use genius_locus_kit::coordinator::EstateCoordinator;
    use locus_kit::{drawer_store::DrawerStore, drawer_store_inmemory::InMemoryDrawerStore,
                    estate_types::OwnerCredentials};

    const NOW: i64 = 1_700_000_000;
    let mut coord = EstateCoordinator::new();
    let store: Arc<dyn DrawerStore> = Arc::new(
        InMemoryDrawerStore::new(NOW, None).expect("store"),
    );
    let handle = coord
        .open(store, OwnerCredentials::new("test"), 0, i64::MAX)
        .expect("open");
    coord.seed_default_wings(&handle, NOW).expect("seed");

    // An empty InMemory estate has an all-false bit series. The call must
    // complete without panic, and the arguments are valid.
    let result = super::run_rhythm_from_estate(
        &coord, &handle,
        0,
        3600,
        8,
        NOW,   // ending_at: no system clock is read
        3,
    );
    assert!(result.is_ok(), "run_rhythm_from_estate must not error on empty InMemory estate");
    let out = result.unwrap();
    // All-false series (no drawers) → no dominant periods (B-8 guard in FFT lens).
    let direct = run_rhythm(&vec![false; 8], 3600.0, 3);
    assert_eq!(out.periods, direct.periods,
        "estate result must equal direct call on equivalent all-false series");
    assert_eq!(out.bucket_count, 8);
}

// CK-RH-5 (Rust): run_rhythm_from_estate rejects bit > 255.
#[test]
fn ck_rh5_invalid_bit_returns_error() {
    use std::sync::Arc;
    use genius_locus_kit::coordinator::EstateCoordinator;
    use locus_kit::{drawer_store::DrawerStore, drawer_store_inmemory::InMemoryDrawerStore,
                    estate_types::OwnerCredentials};

    const NOW: i64 = 1_700_000_000;
    let mut coord = EstateCoordinator::new();
    let store: Arc<dyn DrawerStore> = Arc::new(
        InMemoryDrawerStore::new(NOW, None).expect("store"),
    );
    let handle = coord
        .open(store, OwnerCredentials::new("test"), 0, i64::MAX)
        .expect("open");
    coord.seed_default_wings(&handle, NOW).expect("seed");

    let result = super::run_rhythm_from_estate(
        &coord, &handle,
        256, // out of range: must return Err
        3600,
        8,
        NOW,
        3,
    );
    assert!(result.is_err(), "bit > 255 must return Err");
}
