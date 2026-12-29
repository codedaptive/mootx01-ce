// codechi:test rit
use aria_mcp::v2::contradictions::{
    candidate_evidence_from_drawers, coordinator_candidate_evidence, V2ContradictionCandidate,
};
use std::sync::{Arc, Mutex};

#[test]
fn public_candidate_evidence_is_bounded_fresh_and_never_bypasses_provenance() {
    use locus_kit::{
        drawer::Drawer,
        drawer_store::conflict_proposal_digests,
    };

    let source_id = "aaaaaaaa-0000-4000-8000-000000000001";
    let target_id = "bbbbbbbb-0000-4000-8000-000000000002";
    let source = Drawer::new(source_id, "é".repeat(513), "room", "test", 1, "model");
    let target = Drawer::new(target_id, "The launch window is Tuesday.", "room", "test", 2, "model");
    let renewal = "tier2:negation_asymmetry@1";
    let (source_digest, evidence_digest) = conflict_proposal_digests(&source, &target, 2, renewal);
    let candidate = V2ContradictionCandidate {
        candidate_id: "candidate_opaque".to_owned(),
        source_memory_id: source_id.to_owned(),
        target_memory_id: target_id.to_owned(),
        tier: 2,
        rule_or_cue_version: "negation_asymmetry@1".to_owned(),
        renewal_identity: renewal.to_owned(),
        source_digest,
        evidence_digest,
    };

    let evidence = candidate_evidence_from_drawers(
        std::slice::from_ref(&candidate),
        &[source.clone(), target.clone()],
    )
    .unwrap();
    assert_eq!(evidence[0].candidate_id, "candidate_opaque");
    assert_eq!(evidence[0].source_memory_id, source_id);
    assert_eq!(evidence[0].source_excerpt.chars().count(), 512);
    assert_eq!(evidence[0].target_excerpt, "The launch window is Tuesday.");

    let duplicate = Drawer::new(source_id.to_uppercase(), "duplicate", "room", "test", 1, "model");
    assert!(candidate_evidence_from_drawers(
        std::slice::from_ref(&candidate),
        &[source.clone(), duplicate, target.clone()],
    )
    .is_err());

    let mut changed = source.clone();
    changed.content.push_str(" changed");
    assert!(candidate_evidence_from_drawers(
        std::slice::from_ref(&candidate),
        &[changed, target.clone()],
    )
    .is_err());

    let mut restricted = source;
    restricted.provenance = 63 << 30;
    assert!(candidate_evidence_from_drawers(&[candidate], &[restricted, target]).is_err());
}

#[test]
fn coordinator_hydration_resolves_uppercase_storage_spelling() {
    use genius_locus_kit::coordinator::EstateCoordinator;
    use locus_kit::{
        drawer::Drawer,
        drawer_store::{conflict_proposal_digests, DrawerStore},
        drawer_store_inmemory::InMemoryDrawerStore,
        estate_types::OwnerCredentials,
    };

    let source_id = "aaaaaaaa-0000-4000-8000-000000000001";
    let target_id = "bbbbbbbb-0000-4000-8000-000000000002";
    let source = Drawer::new(source_id.to_uppercase(), "original source", "room", "test", 1, "model");
    let target = Drawer::new(target_id, "target", "room", "test", 2, "model");
    let renewal = "tier2:negation_asymmetry@1";
    let (source_digest, evidence_digest) = conflict_proposal_digests(&source, &target, 2, renewal);
    let candidate = V2ContradictionCandidate {
        candidate_id: "candidate_opaque".to_owned(),
        source_memory_id: source_id.to_owned(),
        target_memory_id: target_id.to_owned(),
        tier: 2,
        rule_or_cue_version: "negation_asymmetry@1".to_owned(),
        renewal_identity: renewal.to_owned(),
        source_digest,
        evidence_digest,
    };
    let store = Arc::new(InMemoryDrawerStore::new(1_700_000_000, None).unwrap());
    store.add_drawer(&source, 1).unwrap();
    store.add_drawer(&target, 2).unwrap();
    let coordinator = Arc::new(Mutex::new(EstateCoordinator::new()));
    let handle = coordinator
        .lock()
        .unwrap()
        .open(store.clone(), OwnerCredentials::new("owner"), 0, 100)
        .unwrap();

    let evidence = coordinator_candidate_evidence(
        &coordinator,
        &handle,
        std::slice::from_ref(&candidate),
    )
    .unwrap();
    assert_eq!(evidence[0].source_memory_id, source_id);
    assert_eq!(evidence[0].source_excerpt, "original source");

    let row_store = store.storage().expect("in-memory storage must be exposed").row_store();
    let mut duplicate = row_store
        .query("drawers", None, &[], None, None)
        .unwrap()
        .into_iter()
        .find(|row| row.get("id") == Some(&persistence_kit::types::TypedValue::Text(source_id.to_uppercase())))
        .expect("uppercase source row");
    duplicate.values.insert(
        "id".to_owned(),
        persistence_kit::types::TypedValue::Text(source_id.to_owned()),
    );
    // PERSISTENCEKIT_SPEC I-28: a TEXT key is compared by bytes, as SQLite
    // does, so the lowercase spelling is a second row beside the stored
    // uppercase one. The store never folds the case; the hydration above
    // resolved the uppercase row itself.
    assert!(row_store.insert("drawers", duplicate.values).is_ok());
}
