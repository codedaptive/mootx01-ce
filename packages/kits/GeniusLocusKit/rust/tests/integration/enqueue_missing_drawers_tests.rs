// Swift twin: EnqueueMissingDrawersTests.swift.
use std::collections::{BTreeMap, HashSet};
use std::sync::Arc;

use corpus_kit::corpus::EmbeddingModelConfig;
use genius_locus_kit::coordinator::{
    EstateCoordinator, EstateKind, EstateLifetime, EstateProvisionParams, SyncMode,
    VerbDispatchError,
};
use genius_locus_kit::handle::EstateHandle;
use genius_locus_kit::intake::MissingDrawersReport;
use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
use locus_kit::estate_types::OwnerCredentials;
use persistence_kit::inmemory::InMemoryStorage;
use persistence_kit::storage::Storage;
use uuid::Uuid;

use crate::encode_intake_support::{capture_frame, provision_glk_estate, NOW};

fn tree(coord: &EstateCoordinator, handle: &EstateHandle) -> BTreeMap<Uuid, (String, i32, Option<String>, i64)> {
    let estate = coord.estate_for(handle).unwrap();
    let nodes = estate.node_store().unwrap();
    let mut result = BTreeMap::new();
    let mut pending = vec![nodes.root_node().unwrap().unwrap()];
    while let Some(node) = pending.pop() {
        pending.extend(nodes.child_nodes(node.id).unwrap());
        result.insert(node.id, (node.lookup_name, node.depth, node.merkle_root.map(|r| format!("{r:?}")), node.updated_at));
    }
    result
}

#[test]
fn captured_drawers_enqueue_once() {
    for count in [1, 3] {
        let (mut coord, handle) = provision_glk_estate();
        coord.set_reindex_max_jobs_for_tests(2);
        let gate = coord.foreground_gate();
        let _held = gate.enter();
        let drawers = coord.capture_batch(&handle, (0..count)
            .map(|i| capture_frame(&format!("orchard record {i}"))).collect(), NOW).unwrap();
        let excluded = coord.capture_batch(&handle, vec![capture_frame("excluded record")], NOW).unwrap();
        let ids: HashSet<String> = drawers.into_iter().map(|d| d.id).collect();
        let excluded_ids: HashSet<String> = excluded.into_iter().map(|d| d.id).collect();
        assert_eq!(coord.enqueue_missing_drawers(&handle, Some(&ids), NOW).unwrap(), MissingDrawersReport { enqueued: count, missing: count });
        assert_eq!(coord.enqueue_missing_drawers(&handle, Some(&ids), NOW).unwrap(), MissingDrawersReport { enqueued: 0, missing: 0 });
        assert_eq!(coord.enqueue_missing_drawers(&handle, Some(&excluded_ids), NOW).unwrap(), MissingDrawersReport { enqueued: 1, missing: 1 });
    }
}

#[test]
fn enqueue_missing_drawers_report_counts_the_sweeps_missing_set_when_a_rival_sweep_queues_first() {
    for (rival_count, rival_report, outer_report) in [
        (1, MissingDrawersReport { enqueued: 1, missing: 1 }, MissingDrawersReport { enqueued: 1, missing: 2 }),
        (2, MissingDrawersReport { enqueued: 2, missing: 2 }, MissingDrawersReport { enqueued: 0, missing: 2 }),
    ] {
        let (mut coord, handle) = provision_glk_estate();
        let gate = coord.foreground_gate();
        let _held = gate.enter();
        let drawers = coord.capture_batch(&handle, (0..2)
            .map(|i| capture_frame(&format!("rival sweep drawer {i}"))).collect(), NOW).unwrap();
        let ids: HashSet<String> = drawers.iter().map(|d| d.id.clone()).collect();
        let rival: HashSet<String> = drawers.iter().take(rival_count).map(|d| d.id.clone()).collect();
        coord.set_reindex_pass_start_hook_for_tests(move |coord: &mut EstateCoordinator| {
            assert_eq!(coord.enqueue_missing_drawers(&handle, Some(&rival), NOW).unwrap(), rival_report);
        });
        assert_eq!(coord.enqueue_missing_drawers(&handle, Some(&ids), NOW).unwrap(), outer_report);
    }
}

#[test]
fn enqueue_missing_drawers_allows_capture_between_passes() {
    let (mut coord, handle) = provision_glk_estate();
    coord.set_reindex_max_jobs_for_tests(2);
    let gate = coord.foreground_gate();
    let _held = gate.enter();
    let drawers = coord.capture_batch(&handle, (0..5)
        .map(|i| capture_frame(&format!("planned drawer {i}"))).collect(), NOW).unwrap();
    let ids: HashSet<String> = drawers.into_iter().map(|d| d.id).collect();
    let mut plan = coord.plan_missing_drawers(&handle, Some(&ids), NOW).unwrap().unwrap();

    assert_eq!(coord.enqueue_missing_pass(&mut plan).unwrap(), Some(2));
    let outside = coord.capture_batch(&handle, vec![capture_frame("outside the plan")], NOW).unwrap();
    assert_eq!(outside.len(), 1);
    assert!(!ids.contains(&outside[0].id));
    assert_eq!(coord.enqueue_missing_pass(&mut plan).unwrap(), Some(2));
    assert_eq!(coord.enqueue_missing_pass(&mut plan).unwrap(), Some(1));
    assert_eq!(coord.enqueue_missing_pass(&mut plan).unwrap(), None);
    assert_eq!(coord.finish_missing_drawers(plan).unwrap(), 5);
    assert_eq!(coord.corpus_for(&handle).unwrap().live_encode_content_ids().unwrap(), ids);
}

#[test]
fn enqueue_missing_drawers_skips_jobs_queued_between_passes() {
    let (mut coord, handle) = provision_glk_estate();
    coord.set_reindex_max_jobs_for_tests(1);
    let gate = coord.foreground_gate();
    let _held = gate.enter();
    let drawers = coord.capture_batch(&handle, (0..3)
        .map(|i| capture_frame(&format!("overlapping drawer {i}"))).collect(), NOW).unwrap();
    let ids: HashSet<String> = drawers.into_iter().map(|d| d.id).collect();
    let mut plan = coord.plan_missing_drawers(&handle, Some(&ids), NOW).unwrap().unwrap();

    assert_eq!(coord.enqueue_missing_pass(&mut plan).unwrap(), Some(1));
    assert_eq!(coord.enqueue_missing_drawers(&handle, Some(&ids), NOW).unwrap(), MissingDrawersReport { enqueued: 2, missing: 2 });
    assert_eq!(coord.enqueue_missing_pass(&mut plan).unwrap(), Some(0));
    assert_eq!(coord.enqueue_missing_pass(&mut plan).unwrap(), Some(0));
    assert_eq!(coord.enqueue_missing_pass(&mut plan).unwrap(), None);
    assert_eq!(coord.finish_missing_drawers(plan).unwrap(), 1);
    assert_eq!(coord.corpus_for(&handle).unwrap().live_encode_content_ids().unwrap(), ids);
}

#[test]
fn enqueue_missing_drawers_skips_drawers_indexed_between_passes() {
    let (mut coord, handle) = provision_glk_estate();
    coord.set_reindex_max_jobs_for_tests(1);
    let gate = coord.foreground_gate();
    let held = gate.enter();
    let drawers = coord.capture_batch(&handle, (0..3)
        .map(|i| capture_frame(&format!("indexed between passes {i}"))).collect(), NOW).unwrap();
    let ids: HashSet<String> = drawers.into_iter().map(|d| d.id).collect();
    let mut plan = coord.plan_missing_drawers(&handle, Some(&ids), NOW).unwrap().unwrap();

    assert_eq!(coord.enqueue_missing_pass(&mut plan).unwrap(), Some(1));
    assert_eq!(coord.enqueue_missing_drawers(&handle, Some(&ids), NOW).unwrap(), MissingDrawersReport { enqueued: 2, missing: 2 });
    drop(held);
    coord.await_encode_drain(&handle).unwrap();
    let corpus = coord.corpus_for(&handle).unwrap();
    assert!(corpus.live_encode_content_ids().unwrap().is_empty());
    assert_eq!(corpus.indexed_source_ids_among(&ids).unwrap(), ids);
    assert_eq!(coord.enqueue_missing_pass(&mut plan).unwrap(), Some(0));
    assert_eq!(coord.enqueue_missing_pass(&mut plan).unwrap(), Some(0));
    assert_eq!(coord.enqueue_missing_pass(&mut plan).unwrap(), None);
    assert_eq!(coord.finish_missing_drawers(plan).unwrap(), 1);
    assert!(corpus.live_encode_content_ids().unwrap().is_empty());
}

#[test]
fn enqueue_missing_drawers_refuses_pass_after_close() {
    let mut fixture = crate::finisher_estate::FinisherEstate::provision(0, 1, 0, false);
    let handle = fixture.handle;
    let coord = &mut fixture.coord;
    let storage = coord.inventory_snapshot_storage(&handle).unwrap();
    let store = Arc::new(InMemoryDrawerStore::with_dyn_storage(Arc::clone(&storage), NOW, None).unwrap());
    coord.set_reindex_max_jobs_for_tests(1);
    let corpus = coord.corpus_for(&handle).unwrap();
    let gate = coord.foreground_gate();
    let _held = gate.enter();
    let drawers = coord.capture_batch(&handle, (0..3)
        .map(|i| capture_frame(&format!("closing drawer {i}"))).collect(), NOW).unwrap();
    let ids: HashSet<String> = drawers.into_iter().map(|d| d.id).collect();
    let mut plan = coord.plan_missing_drawers(&handle, Some(&ids), NOW).unwrap().unwrap();

    assert_eq!(coord.enqueue_missing_pass(&mut plan).unwrap(), Some(1));
    let queued = corpus.live_encode_content_ids().unwrap();
    assert_eq!(queued.len(), 1);
    assert!(queued.is_subset(&ids));
    coord.close(&handle).unwrap();
    assert!(matches!(coord.enqueue_missing_pass(&mut plan), Err(VerbDispatchError::EstateNotOpen { .. })));
    let reopened = coord.open(store, OwnerCredentials::new("finisher-wal-bound"), 1, 10).unwrap();
    coord.wire_glk_substores(&reopened, storage, vec![EmbeddingModelConfig::Deterministic], NOW).unwrap();
    assert_eq!(coord.corpus_for(&reopened).unwrap().live_encode_content_ids().unwrap(), queued);
}

#[test]
fn enqueue_missing_drawers_refuses_pass_after_reopen() {
    let (mut coord, handle) = provision_glk_estate();
    coord.set_reindex_max_jobs_for_tests(1);
    let storage = coord.inventory_snapshot_storage(&handle).unwrap();
    let store = Arc::new(InMemoryDrawerStore::with_dyn_storage(Arc::clone(&storage), NOW, None).unwrap());
    let corpus = coord.corpus_for(&handle).unwrap();
    let gate = coord.foreground_gate();
    let _held = gate.enter();
    let drawers = coord.capture_batch(&handle, (0..3)
        .map(|i| capture_frame(&format!("reopened drawer {i}"))).collect(), NOW).unwrap();
    let ids: HashSet<String> = drawers.into_iter().map(|d| d.id).collect();
    let mut plan = coord.plan_missing_drawers(&handle, Some(&ids), NOW).unwrap().unwrap();
    assert_eq!(coord.enqueue_missing_pass(&mut plan).unwrap(), Some(1));
    coord.close(&handle).unwrap();
    let reopened = coord.open(store, OwnerCredentials::new("owner-encode-intake-tests"), 1, 10).unwrap();
    assert_eq!(reopened, handle);
    let fresh = crate::attached_corpus::attached_corpus(&coord, &handle, vec![EmbeddingModelConfig::Deterministic]);
    coord.register_corpus(&handle, fresh).unwrap();
    assert!(coord.estate_for(&handle).is_ok());
    assert!(matches!(coord.enqueue_missing_pass(&mut plan),
        Err(VerbDispatchError::EstateNotOpen { estate_uuid }) if estate_uuid == handle.estate_uuid));
    assert!(corpus.live_encode_content_ids().unwrap().is_empty());
}

#[test]
fn closed_handle_is_refused() {
    let (mut coord, handle) = provision_glk_estate();
    coord.close(&handle).unwrap();
    assert!(matches!(coord.enqueue_missing_drawers(&handle, None, NOW), Err(VerbDispatchError::EstateNotOpen { .. })));
}

#[test]
fn locus_only_estate_has_nothing_to_enqueue() {
    let storage = Arc::new(InMemoryStorage::with_estate(Uuid::new_v4()));
    let database = crate::new_database::new_database(storage.as_ref());
    let store: Arc<dyn DrawerStore> = Arc::new(InMemoryDrawerStore::with_storage(Arc::clone(&storage), NOW, None).unwrap());
    let storage: Arc<dyn Storage> = storage;
    let mut coord = EstateCoordinator::new();
    let handle = coord.provision(database, store, storage, None, OwnerCredentials::new("enqueue-test"),
        EstateProvisionParams { estate_name: "Locus only".into(), kind: EstateKind::LocusOnly,
            zoom_window_low: 1, zoom_window_high: 10, framework_profile: "Test".into(),
            sync_mode: SyncMode::None, lifetime: EstateLifetime::Durable },
        vec![EmbeddingModelConfig::Deterministic]).unwrap();
    coord.capture_batch(&handle, vec![capture_frame("locus only drawer")], NOW).unwrap();
    assert_eq!(coord.enqueue_missing_drawers(&handle, None, NOW).unwrap(), MissingDrawersReport { enqueued: 0, missing: 0 });
}

#[test]
fn scoped_and_full_rollups_match_full_recompute() {
    for scoped in [true, false] {
        let (mut coord, handle) = provision_glk_estate();
        let mut untouched = capture_frame("a drawer in the untouched room");
        untouched.room = "untouched".into();
        coord.capture_batch(&handle, vec![untouched], NOW).unwrap();
        let (corpus, jobs, _, _) = coord.sweep_reindex_missing(&handle, None, NOW).unwrap().unwrap();
        corpus.enqueue_change_batch(&jobs).unwrap();
        coord.await_encode_drain(&handle).unwrap();
        let gate = coord.foreground_gate();
        let _held = gate.enter();
        coord.estate_for(&handle).unwrap().recompute_all_merkle_roots(NOW + 1_000).unwrap();
        let mut target = capture_frame("a drawer in the target room");
        target.room = "target".into();
        let mut target_two = capture_frame("another drawer in the target room");
        target_two.room = "target".into();
        let drawers = coord.capture_batch(&handle, vec![target, target_two], NOW + 2_000).unwrap();
        let ids: HashSet<String> = drawers.into_iter().map(|d| d.id).collect();
        let scope = if scoped { Some(&ids) } else { None };
        assert_eq!(coord.enqueue_missing_drawers(&handle, scope, NOW + 3_000).unwrap(), MissingDrawersReport { enqueued: 2, missing: 2 });
        let after = tree(&coord, &handle);
        if scoped {
            let room = after.values().find(|(name, depth, _, _)| name == "untouched" && *depth == 2).unwrap();
            assert_eq!(room.3, NOW + 1_000);
        }
        coord.estate_for(&handle).unwrap().recompute_all_merkle_roots(NOW + 4_000).unwrap();
        let full = tree(&coord, &handle);
        let roots = |t: &BTreeMap<Uuid, (String, i32, Option<String>, i64)>| {
            t.iter().map(|(id, node)| (*id, node.2.clone())).collect::<BTreeMap<_, _>>()
        };
        assert_eq!(roots(&after), roots(&full), "scoped={scoped}");
    }
}

#[test]
fn already_indexed_drawers_do_not_roll_up() {
    let (mut coord, handle) = provision_glk_estate();
    coord.capture_batch(&handle, vec![capture_frame("already indexed drawer")], NOW).unwrap();
    let (corpus, jobs, _, _) = coord.sweep_reindex_missing(&handle, None, NOW).unwrap().unwrap();
    corpus.enqueue_change_batch(&jobs).unwrap();
    coord.await_encode_drain(&handle).unwrap();
    let gate = coord.foreground_gate();
    let _held = gate.enter();
    coord.estate_for(&handle).unwrap().recompute_all_merkle_roots(NOW + 1_000).unwrap();
    let before = tree(&coord, &handle);
    assert_eq!(coord.enqueue_missing_drawers(&handle, None, NOW + 2_000).unwrap(), MissingDrawersReport { enqueued: 0, missing: 0 });
    let after = tree(&coord, &handle);
    assert_eq!(before, after);
}
