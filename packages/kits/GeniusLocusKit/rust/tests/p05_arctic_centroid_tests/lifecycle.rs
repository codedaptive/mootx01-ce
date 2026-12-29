// codechi:test rit
use genius_locus_kit::EstateCoordinator;
use locus_kit::adjectives::AdjectiveSensitivity;
use locus_kit::drawer_operational::CaptureChannel;
use locus_kit::estate_types::LatticeAnchor;
use locus_kit::filter::Filter;
use locus_kit::frames::CaptureFrame;
use uuid::Uuid;

use super::support::{add_encoded_drawers, environment, NOW};

#[test]
fn source_rewrite_expunge_rebin_and_unpublished_shadow_preserve_only_current_sibling_evidence() {
    let (fixture, coordinator, handle, vectors, captured, _) = environment();
    let build = coordinator.rebuild_container_centroids(&handle, NOW / 1000, 10_000)
        .expect("initial centroid checkpoint");
    let query = |coordinator: &EstateCoordinator| coordinator.query_container_signal(&handle,
        &fixture.query, &Filter::All(vec![]), 16, None).expect("public Q04 read");
    let before = query(&coordinator);
    let recovery = before.items.iter().find(|item| item.container.as_ref()
        .is_some_and(|meta| meta.distinct_source_count == 3 && meta.span_count == 7)).unwrap().clone();
    let operations = before.items.iter().find(|item| item.container.as_ref()
        .is_some_and(|meta| meta.distinct_source_count == 4 && meta.span_count == 5)).unwrap().clone();

    // Simulate a completed shadow write with no serving-checkpoint CAS.
    vectors.upsert_container_vector(&recovery.id, &build.model_id, build.span_generation,
        "unpublished-shadow", "1.0", &[0.0, 1.0], NOW + 1_000).expect("write shadow kind-3 row");
    let after_shadow = query(&coordinator);
    let still_recovery = after_shadow.items.iter().find(|item| item.id == recovery.id).unwrap();
    assert_eq!(still_recovery.score, recovery.score);
    assert_eq!(still_recovery.container, recovery.container,
        "an unpublished shadow vector cannot move the serving checkpoint");
    assert!(coordinator.rebuild_container_centroids(&handle, NOW / 1000 + 1, 1).is_err(),
        "an over-budget rebuild fails before checkpoint publication");
    let after_failed_build = query(&coordinator);
    let preserved = after_failed_build.items.iter().find(|item| item.id == recovery.id).unwrap();
    assert_eq!(preserved.container, recovery.container,
        "a failed rebuild leaves the prior serving checkpoint readable");

    let compiler_id = captured.get("compiler-build").unwrap();
    coordinator.expunge(&handle, compiler_id, "P05 centroid lifecycle", true, NOW + 2_000, locus_kit::adjectives::AdjectiveSensitivity::Elevated, false)
        .expect("expunge one operations member");
    let after_expunge = query(&coordinator);
    assert!(!after_expunge.items.iter().any(|item| item.id == operations.id && item.container.as_ref().is_some_and(|c| c.distinct_source_count == 4)),
        "the changed operations fold is refused while its prior revision is selected");
    assert!(after_expunge.items.iter().any(|item| item.id == recovery.id
        && item.container.as_ref().is_some_and(|meta| meta.distinct_source_count == 3)),
        "the unaffected recovery sibling remains admitted");
    coordinator.rebuild_container_centroids(&handle, NOW / 1000 + 2, 10_000)
        .expect("republish changed operations fold");
    let after_expunge_rebuild = query(&coordinator);
    assert!(after_expunge_rebuild.items.iter().any(|item| item.id == operations.id
        && item.container.as_ref().is_some_and(|meta|
            meta.distinct_source_count == 3 && meta.span_count == 4)),
        "the operations room is republished from its three live sources");

    coordinator.estate_for(&handle).expect("Locus estate").rebin_room("engineering", "recovery", NOW + 3_000)
        .expect("re-bin recovery room");
    let after_rebin = query(&coordinator);
    assert!(!after_rebin.items.iter().any(|item| item.id == recovery.id),
        "the old recovery room centroid is invalid after membership moves to chests");
    assert!(after_rebin.items.iter().any(|item| item.id == operations.id
        && item.container.as_ref().is_some_and(|meta|
            meta.distinct_source_count == 3 && meta.span_count == 4)),
        "rebinning one room does not discard its unchanged sibling");

    let worker_id = captured.get(&fixture.rewrite.source_key).unwrap();
    let worker = fixture.rooms.iter().flat_map(|room| &room.sources)
        .find(|source| source.key == fixture.rewrite.source_key).unwrap();
    let mut rewrite = CaptureFrame::new(&fixture.rewrite.text, CaptureChannel::Typed, "recovery",
        LatticeAnchor::udc("000"), "p05-tests", "p05-fixed");
    rewrite.wing = Some("engineering".into());
    rewrite.sensitivity = AdjectiveSensitivity::Normal;
    rewrite.lineage_id = Some(Uuid::parse_str(&worker.id).expect("rewrite lineage"));
    coordinator.capture(&handle, rewrite, NOW + 4_000).expect("rewrite source in same lineage");
    let arctic = coordinator.query_arctic_signal(&handle, &fixture.query,
        &Filter::All(vec![]), 16, None).expect("public Q01 after rewrite");
    assert!(!arctic.items.iter().any(|item| item.id.as_str() == worker_id.as_str()
        || item.content.contains("lease watcher")), "old spans cannot return superseded source evidence");

    let rebuilt = coordinator.rebuild_container_centroids(&handle, NOW / 1000 + 5, 10_000)
        .expect("rebuild after source and node changes");
    assert!(rebuilt.retired + rebuilt.withheld >= 1, "changed and undersized containers are retired or withheld");
    let final_read = query(&coordinator);
    assert!(!final_read.items.iter().any(|item| item.container.as_ref()
        .is_some_and(|meta| meta.distinct_source_count == 3 && meta.span_count == 7)),
        "rewriting the span-bearing member removes the old recovery fold");
    assert!(final_read.items.iter().any(|item| item.id == operations.id
        && item.container.as_ref().is_some_and(|meta|
            meta.distinct_source_count == 3 && meta.span_count == 4)),
        "the sibling room is rebuilt from its three remaining sources");
}

/// A committed mutation never reports failure because its post-commit centroid fold lost a race
/// to a concurrent fold (a span-encode drain folding a sibling drawer). One lost commit is retried
/// and folds; losing every attempt leaves the estate owed a centroid rebuild and still returns
/// `Ok`, with the state change applied. Swift twin: `committedMutationSurvivesLostCentroidRaces`.
#[test]
fn committed_mutation_survives_lost_centroid_races() {
    use locus_kit::adjectives::State;
    use locus_kit::frames::MutationKind;
    let (fixture, coordinator, handle, vectors, _, _) = environment();
    let ids = add_encoded_drawers(&coordinator, &handle, &vectors, "race-room", 3, "r", &fixture.model_version);
    coordinator.fold_freshly_encoded_container_centroid_sources(&handle, &ids, NOW).unwrap();
    coordinator.settle_container_centroids(&handle, NOW).unwrap();
    assert!(!coordinator.container_centroids_owed(&handle).unwrap());
    let state = |id: &str| coordinator.estate_for(&handle).unwrap().drawer_by_id(id).unwrap().unwrap().state();

    // One lost race: the retry re-reads and folds, and the contest reports success.
    coordinator.force_centroid_commit_losses_for_tests(1);
    coordinator.mutate_at(&handle, &ids[0], MutationKind::Contest, None, NOW)
        .expect("a contest whose first centroid fold lost a race still succeeds");
    assert_eq!(state(&ids[0]), State::Contested);
    coordinator.settle_container_centroids(&handle, NOW).unwrap();
    assert!(!coordinator.container_centroids_owed(&handle).unwrap());

    // Every attempt loses: the resolve still reports success, the state changed, and the
    // durable repair marker leaves the estate owed a centroid rebuild.
    coordinator.force_centroid_commit_losses_for_tests(EstateCoordinator::DERIVED_CENTROID_FOLD_ATTEMPTS);
    coordinator.mutate_at(&handle, &ids[0], MutationKind::Resolve, None, NOW)
        .expect("a committed resolve is not reported as failed when every centroid fold loses");
    assert_eq!(state(&ids[0]), State::Active);
    assert!(coordinator.container_centroids_owed(&handle).unwrap(), "the drawer is owed a fold");
    // Exactly DERIVED_CENTROID_FOLD_ATTEMPTS attempts consumed the forced losses: the next fold commits.
    coordinator.fold_container_centroid_sources(&handle, &ids[..1], NOW)
        .expect("no forced loss is left over");
    coordinator.settle_container_centroids(&handle, NOW).unwrap();
    assert!(!coordinator.container_centroids_owed(&handle).unwrap(), "the rebuild settles the debt");
}
