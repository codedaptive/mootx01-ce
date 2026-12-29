// codechi:test rit
// Past 150 lines: its three T19-T21 tests run 37 to 54 lines each, moved whole.

use std::sync::Arc;
use corpus_kit::corpus::EmbeddingModelConfig;
use genius_locus_kit::coordinator::EstateCoordinator;
use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
use locus_kit::estate_types::OwnerCredentials;

use super::support::{resolve_names, wing_of, room_of, NOW, make_stores, glk_params};

// ─────────────────────────────────────────────────────────────────────────────
// –Serve-path wing seeding via seed_default_wings
//
// Parity of Swift `ServePathWingSeedingTests` (ServePathWingSeedingTests.swift).
//
// Background: `mootx01 serve` opens estates via coord.open (not provision), so a
// bare-opened estate has zero wings until `EstateCoordinator::seed_default_wings`
// runs. These tests prove the method works and is idempotent.
// ─────────────────────────────────────────────────────────────────────────────

/// T19: Serve-style open (coord.open, no provision) + seed_default_wings produces
/// exactly 7 wings each with one _charter drawer.
///
/// Mirrors Swift T19: `serveStyleOpenThenSeedDefaultWingsYieldsSevenWings`.
#[test]
fn t19_serve_style_open_seed_default_wings_yields_seven_wings() {
    use locus_kit::default_wings::{HINT_ROOM, DEFAULT_WINGS};

    let mut coord = EstateCoordinator::new();
    // Bare open — no provision, no wing seeding.
    let store: Arc<dyn DrawerStore> = Arc::new(InMemoryDrawerStore::new(NOW, None).unwrap());
    let handle = coord
        .open(Arc::clone(&store), OwnerCredentials::new("serve-test"), 0, 100)
        .expect("bare open must succeed");

    // Before seeding: the bare opened estate must have zero drawers.
    let estate = coord.estate_for(&handle).expect("estate must be open");
    let drawers_before = estate.all_drawers().expect("all_drawers must succeed");
    assert!(
        drawers_before.is_empty(),
        "bare open (no provision) must produce zero drawers — wings are absent; got {}",
        drawers_before.len()
    );

    // The fix: seed_default_wings seeds the 7 default wings idempotently.
    coord
        .seed_default_wings(&handle, NOW)
        .expect("seed_default_wings must succeed");

    // After seeding: exactly 7 wings each with one hint drawer (AI_Charter_Hint room).
    let estate = coord.estate_for(&handle).expect("estate must be open after seeding");
    let all_drawers = estate.all_drawers().expect("all_drawers must succeed");
    let names = resolve_names(&coord, &handle, &all_drawers);
    let hints: Vec<_> = all_drawers.iter().filter(|d| room_of(&names, d) == HINT_ROOM).collect();

    let wing_names: std::collections::HashSet<String> = hints.iter().map(|d| wing_of(&names, d)).collect();
    let expected: std::collections::HashSet<String> = DEFAULT_WINGS.iter().map(|w| w.name.to_string()).collect();
    assert_eq!(
        wing_names, expected,
        "seed_default_wings must produce exactly the 7 default wing names; got {:?}",
        wing_names
    );
    assert_eq!(
        hints.len(),
        DEFAULT_WINGS.len(),
        "must have exactly one hint drawer per wing; got {}",
        hints.len()
    );

    // Each wing has exactly one hint drawer.
    for wing in DEFAULT_WINGS {
        let wing_hints: Vec<_> = hints.iter().filter(|d| wing_of(&names, d) == wing.name).collect();
        assert_eq!(
            wing_hints.len(), 1,
            "wing '{}' must have exactly 1 hint drawer after seed_default_wings; got {}",
            wing.name, wing_hints.len()
        );
    }
}

/// T20: Calling seed_default_wings twice is idempotent — no duplicate hint drawers.
///
/// Mirrors Swift T20: `seedDefaultWingsTwiceIsIdempotentNoDuplicateCharters`.
/// Simulates the serve restart scenario: process exits, estate is re-opened,
/// seed_default_wings is called again — must be a no-op on the second call.
#[test]
fn t20_seed_default_wings_twice_is_idempotent() {
    use locus_kit::default_wings::{HINT_ROOM, DEFAULT_WINGS};

    let mut coord = EstateCoordinator::new();
    let store: Arc<dyn DrawerStore> = Arc::new(InMemoryDrawerStore::new(NOW, None).unwrap());
    let handle = coord
        .open(Arc::clone(&store), OwnerCredentials::new("serve-test"), 0, 100)
        .expect("bare open must succeed");

    // First call seeds 7 wings.
    coord.seed_default_wings(&handle, NOW).expect("first seed_default_wings must succeed");

    // Second call must be a no-op (no additional hint drawers inserted).
    coord.seed_default_wings(&handle, NOW).expect("second seed_default_wings must succeed");

    let estate = coord.estate_for(&handle).expect("estate must still be open");
    let all_drawers = estate.all_drawers().expect("all_drawers must succeed");
    let names = resolve_names(&coord, &handle, &all_drawers);
    let hints: Vec<_> = all_drawers.iter().filter(|d| room_of(&names, d) == HINT_ROOM).collect();

    // Still exactly 7 wing hint drawers — no duplicates from the second call.
    assert_eq!(
        hints.len(),
        DEFAULT_WINGS.len(),
        "seed_default_wings called twice must not produce duplicate hint drawers; got {}",
        hints.len()
    );

    for wing in DEFAULT_WINGS {
        let wing_hints: Vec<_> = hints.iter().filter(|d| wing_of(&names, d) == wing.name).collect();
        assert_eq!(
            wing_hints.len(), 1,
            "wing '{}' must still have exactly 1 hint drawer after second seed_default_wings; got {}",
            wing.name, wing_hints.len()
        );
    }
}

/// T21: seed_default_wings on a provisioned estate is a no-op — all 7 wings
/// already present; no duplicate hint drawers are added.
///
/// Mirrors Swift T21: `seedDefaultWingsOnProvisionedEstateIsNoOp`.
/// Proves that calling seed_default_wings from the serve path on an estate that
/// was provisioned (and then re-opened by a subsequent serve invocation) is safe.
#[test]
// slow: provision seeds hint drawers whose SSC-facts enrichment calls eidetic_lib::lookup, and may wait for the once-per-process FDC load started in the background at estate open (first_capture_warmup.rs).
fn t21_seed_default_wings_on_provisioned_estate_is_no_op() {
    use locus_kit::default_wings::{HINT_ROOM, DEFAULT_WINGS};

    let mut coord = EstateCoordinator::new();
    let (new_database, store, storage) = make_stores();

    // Provision seeds 7 wings as part of its flow.
    let handle = coord
        .provision(
            new_database,
            store,
            storage,
            None,
            OwnerCredentials::new("serve-test"),
            glk_params("T21-Provisioned"),
            vec![EmbeddingModelConfig::Deterministic],
        )
        .expect("provision must succeed");

    let estate = coord.estate_for(&handle).expect("estate must be open");
    let drawers_before = estate.all_drawers().expect("all_drawers must succeed");
    let names_before = resolve_names(&coord, &handle, &drawers_before);
    let hints_before: Vec<_> = drawers_before.iter().filter(|d| room_of(&names_before, d) == HINT_ROOM).collect();
    assert_eq!(
        hints_before.len(),
        DEFAULT_WINGS.len(),
        "provision must have seeded exactly {} hint drawers; got {}",
        DEFAULT_WINGS.len(), hints_before.len()
    );

    // Calling seed_default_wings on a fully-seeded estate must be a complete no-op.
    coord
        .seed_default_wings(&handle, NOW)
        .expect("seed_default_wings on provisioned estate must not fail");

    let estate = coord.estate_for(&handle).expect("estate must still be open");
    let drawers_after = estate.all_drawers().expect("all_drawers must succeed");
    let names_after = resolve_names(&coord, &handle, &drawers_after);
    let hints_after: Vec<_> = drawers_after.iter().filter(|d| room_of(&names_after, d) == HINT_ROOM).collect();

    // Hint drawer count must be unchanged.
    assert_eq!(
        hints_after.len(),
        hints_before.len(),
        "seed_default_wings on a provisioned estate must add 0 hint drawers; before={}, after={}",
        hints_before.len(), hints_after.len()
    );
}
