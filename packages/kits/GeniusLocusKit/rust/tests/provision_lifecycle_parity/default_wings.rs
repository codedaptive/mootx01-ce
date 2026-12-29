// codechi:test rit
// Past 150 lines: its five default-wing seeding tests run 30 to 48 lines each, one behaviour, moved
// whole.

use std::sync::Arc;
use corpus_kit::corpus::EmbeddingModelConfig;
use genius_locus_kit::coordinator::{EstateCoordinator, EstateKind, EstateLifetime, EstateProvisionParams, SyncMode};
use locus_kit::estate_types::OwnerCredentials;

use super::support::{resolve_names, wing_of, room_of, NOW, make_stores, glk_params};

// ─────────────────────────────────────────────────────────────────
// –wing organization — Default wing seeding at provision
//
// Parity targets for Swift DefaultWingSeedingTests (DefaultWingSeedingTests.swift). Seven
// default wings are seeded at provision for every estate kind.
// ─────────────────────────────────────────────────────────────────

/// T14: A freshly provisioned estate exposes exactly 7 distinct wing names
/// drawn from `locus_kit::default_wings::DEFAULT_WINGS`.
#[test]
// slow: provision seeds hint drawers whose SSC-facts enrichment calls eidetic_lib::lookup, and may wait for the once-per-process FDC load started in the background at estate open (first_capture_warmup.rs).
fn provision_seeds_seven_distinct_wings() {
    use locus_kit::default_wings::DEFAULT_WINGS;

    let (new_database, store, storage) = make_stores();
    let mut coord = EstateCoordinator::new();
    let handle = coord
        .provision(
            new_database,
            store,
            storage,
            None,
            OwnerCredentials::new("default-wing-test"),
            glk_params("default-wing-seeding"),
            vec![EmbeddingModelConfig::Deterministic],
        )
        .expect("provision must succeed");

    let estate = coord.estate_for(&handle).expect("estate must be open");
    let all_drawers = estate.all_drawers_bounded(None).expect("all_drawers must succeed");
    let names = resolve_names(&coord, &handle, &all_drawers);
    let wing_names: std::collections::HashSet<String> =
        all_drawers.iter().map(|d| wing_of(&names, d)).collect();

    let expected: std::collections::HashSet<String> =
        DEFAULT_WINGS.iter().map(|w| w.name.to_string()).collect();
    assert_eq!(
        wing_names, expected,
        "provision must seed exactly the 7 default wing names"
    );
}

/// T15: Each of the 7 default wings has exactly one hint drawer in the
/// `AI_Charter_Hint` room (`HINT_ROOM`).
#[test]
// slow: provision seeds hint drawers whose SSC-facts enrichment calls eidetic_lib::lookup, and may wait for the once-per-process FDC load started in the background at estate open (first_capture_warmup.rs).
fn each_default_wing_has_one_hint_drawer() {
    use locus_kit::default_wings::{HINT_ROOM, DEFAULT_WINGS};

    let (new_database, store, storage) = make_stores();
    let mut coord = EstateCoordinator::new();
    let handle = coord
        .provision(
            new_database,
            store,
            storage,
            None,
            OwnerCredentials::new("default-wing-test"),
            glk_params("default-wing-hints"),
            vec![EmbeddingModelConfig::Deterministic],
        )
        .expect("provision must succeed");

    let estate = coord.estate_for(&handle).expect("estate must be open");
    let all_drawers = estate.all_drawers_bounded(None).expect("all_drawers must succeed");
    let names = resolve_names(&coord, &handle, &all_drawers);
    let hints: Vec<_> = all_drawers.iter().filter(|d| room_of(&names, d) == HINT_ROOM).collect();

    assert_eq!(
        hints.len(),
        DEFAULT_WINGS.len(),
        "must have one hint drawer per default wing; got {}",
        hints.len()
    );

    for wing in DEFAULT_WINGS {
        let wing_hints: Vec<_> = hints.iter().filter(|d| wing_of(&names, d) == wing.name).collect();
        assert_eq!(
            wing_hints.len(),
            1,
            "wing '{}' must have exactly 1 hint drawer; got {}",
            wing.name,
            wing_hints.len()
        );
    }
}

/// T16: `DEFAULT_WING_NAME` is "Agentic Memory" and capture lands there.
#[test]
// slow: provision seeds hint drawers whose SSC-facts enrichment calls eidetic_lib::lookup, and may wait for the once-per-process FDC load started in the background at estate open (first_capture_warmup.rs).
fn default_wing_name_is_agentic_memory() {
    use locus_kit::default_wings::DEFAULT_WING_NAME;
    use locus_kit::estate_types::LatticeAnchor;
    use locus_kit::frames::CaptureFrame;

    assert_eq!(
        DEFAULT_WING_NAME, "Agentic Memory",
        "DEFAULT_WING_NAME must be 'Agentic Memory'"
    );

    let (new_database, store, storage) = make_stores();
    let mut coord = EstateCoordinator::new();
    let handle = coord
        .provision(
            new_database,
            Arc::clone(&store),
            storage,
            None,
            OwnerCredentials::new("default-wing-test"),
            glk_params("default-wing-capture"),
            vec![EmbeddingModelConfig::Deterministic],
        )
        .expect("provision must succeed");

    let frame = CaptureFrame::new(
        "arbitrary content",
        locus_kit::drawer_operational::CaptureChannel::Typed,
        "inbox",
        LatticeAnchor::udc("001"),
        "test",
        "test-v1",
    );
    let estate = coord.estate_for(&handle).expect("estate must be open");
    let drawer = estate.capture(frame, NOW).expect("capture must succeed");
    let names = resolve_names(&coord, &handle, std::slice::from_ref(&drawer));
    let wing = wing_of(&names, &drawer);
    assert_eq!(
        wing, DEFAULT_WING_NAME,
        "capture without explicit wing must land in DEFAULT_WING_NAME"
    );
}

/// T17: Hint drawers do NOT carry the "none" embedding sentinel.
/// Hint drawers are normal content — they enter the semantic pipeline.
#[test]
// slow: provision seeds hint drawers whose SSC-facts enrichment calls eidetic_lib::lookup, and may wait for the once-per-process FDC load started in the background at estate open (first_capture_warmup.rs).
fn hint_drawers_do_not_carry_none_embedding_sentinel() {
    use locus_kit::default_wings::HINT_ROOM;

    let (new_database, store, storage) = make_stores();
    let mut coord = EstateCoordinator::new();
    let handle = coord
        .provision(
            new_database,
            store,
            storage,
            None,
            OwnerCredentials::new("default-wing-test"),
            glk_params("default-wing-embedding"),
            vec![EmbeddingModelConfig::Deterministic],
        )
        .expect("provision must succeed");

    let estate = coord.estate_for(&handle).expect("estate must be open");
    let all_drawers = estate.all_drawers_bounded(None).expect("all_drawers must succeed");
    let names = resolve_names(&coord, &handle, &all_drawers);
    let hints: Vec<_> = all_drawers.iter().filter(|d| room_of(&names, d) == HINT_ROOM).collect();

    for hint in &hints {
        assert_ne!(
            hint.embedding_model_id, "none",
            "hint drawer for '{}' must NOT have embedding_model_id == 'none'; got '{}'",
            wing_of(&names, hint), hint.embedding_model_id
        );
    }
}

/// T18: All estate kinds (Glk, CorpusOnly, LocusOnly) seed the 7 default wings.
#[test]
// slow: all three estate kinds must provision their seven default-wing hints; GLK and CorpusOnly also index the hints.
fn all_estate_kinds_seed_default_wings() {
    use locus_kit::default_wings::DEFAULT_WINGS;

    let kinds = [
        (EstateKind::Glk, "default-wings-glk"),
        (EstateKind::CorpusOnly, "default-wings-corpus"),
        (EstateKind::LocusOnly, "default-wings-locus"),
    ];

    for (kind, name) in &kinds {
        let (new_database, store, storage) = make_stores();
        let mut coord = EstateCoordinator::new();
        let params = EstateProvisionParams {
            estate_name: name.to_string(),
            kind: *kind,
            zoom_window_low: 0,
            zoom_window_high: 10,
            framework_profile: "TestProfile".to_string(),
            sync_mode: SyncMode::None,
            lifetime: EstateLifetime::Durable,
        };
        let handle = coord
            .provision(
                new_database,
                store,
                storage,
                None,
                OwnerCredentials::new("default-wing-test"),
                params,
                vec![EmbeddingModelConfig::Deterministic],
            )
            .unwrap_or_else(|_| panic!("provision({:?}) must succeed", kind));

        let estate = coord.estate_for(&handle).expect("estate must be open");
        let all_drawers = estate.all_drawers_bounded(None).expect("all_drawers must succeed");
        let names = resolve_names(&coord, &handle, &all_drawers);
        let wing_names: std::collections::HashSet<String> =
            all_drawers.iter().map(|d| wing_of(&names, d)).collect();

        let expected: std::collections::HashSet<String> =
            DEFAULT_WINGS.iter().map(|w| w.name.to_string()).collect();
        assert_eq!(
            wing_names, expected,
            "{:?} provision must seed all 7 default wings; got {:?}",
            kind, wing_names
        );
    }
}
