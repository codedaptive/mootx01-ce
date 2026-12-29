// codechi:test rit
// encode_unqueued_owed_tests.rs — a drawer is never left unindexed and
// unqueued, and the drain status never reads idle while one is.
//
// Row-only captures (the way a bulk import writes) leave drawers with neither
// index state nor an encode job. Covers:
//   * `encode_unqueued_owed` and the `corpus_encode` lane count them, so a
//     settle loop cannot pass while they are unindexed.
//   * `sweep_reindex_missing(.., Some(ids))` returns jobs only for the drawers
//     it is given; `None` covers every drawer.
//   * once the sweep's jobs drain, the owed count falls by exactly that many.
//
// Swift twin: EncodeUnqueuedOwedTests.swift (which also covers the live-job
// skip and the killed-claimant restart on a durable estate).

use std::collections::HashSet;
use std::sync::Arc;

use corpus_kit::corpus::EmbeddingModelConfig;
use genius_locus_kit::coordinator::{
    DrainStatus, EstateCoordinator, EstateKind, EstateLifetime, EstateProvisionParams, SyncMode,
};
use genius_locus_kit::handle::EstateHandle;
use locus_kit::drawer_operational::CaptureChannel;
use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
use locus_kit::estate_types::{LatticeAnchor, OwnerCredentials};
use locus_kit::frames::CaptureFrame;
use persistence_kit::inmemory::InMemoryStorage;
use persistence_kit::storage::Storage;
use uuid::Uuid;

const NOW: i64 = 1_700_000_000_000;

fn provision() -> (EstateCoordinator, EstateHandle) {
    let storage = Arc::new(InMemoryStorage::with_estate(Uuid::new_v4()));
    let new_database = crate::new_database::new_database(storage.as_ref());
    let store: Arc<dyn DrawerStore> = Arc::new(
        InMemoryDrawerStore::with_storage(Arc::clone(&storage), NOW, None).unwrap(),
    );
    let storage_dyn: Arc<dyn Storage> = storage;
    let mut coord = EstateCoordinator::new();
    let handle = coord
        .provision(
            new_database,
            store,
            storage_dyn,
            None,
            OwnerCredentials::new("encode-unqueued-owed-tests"),
            EstateProvisionParams {
                estate_name: "Encode Unqueued Owed".to_string(),
                kind: EstateKind::Glk,
                zoom_window_low: 0,
                zoom_window_high: 999,
                framework_profile: "Test".to_string(),
                sync_mode: SyncMode::None,
                lifetime: EstateLifetime::Durable,
            },
            vec![EmbeddingModelConfig::Deterministic],
        )
        .expect("provision");
    (coord, handle)
}

fn frame(content: &str) -> CaptureFrame {
    CaptureFrame::new(
        content,
        CaptureChannel::Typed,
        "encode-unqueued-owed-tests",
        LatticeAnchor::udc("000"),
        "encode-unqueued-owed-tests",
        "test-model-v1",
    )
}

fn encode_lane(coord: &EstateCoordinator, handle: &EstateHandle) -> DrainStatus {
    coord
        .drain_statuses_at(handle, NOW)
        .expect("statuses")
        .into_iter()
        .find(|s| s.name == DrainStatus::CORPUS_ENCODE_NAME)
        .expect("corpus_encode lane")
}

#[test]
fn unqueued_drawers_are_owed_and_a_scoped_sweep_returns_only_its_own() {
    let (mut coord, handle) = provision();
    let written = coord
        .capture_batch(
            &handle,
            vec![
                frame("Zirconium tube anneal schedule for the Geneva furnace."),
                frame("Hafnium control rod inventory at the Meyrin site."),
                frame("Niobium alloy tensile results from the Basel lab."),
                frame("Tantalum capacitor lot traced to the Zurich supplier."),
            ],
            NOW,
        )
        .expect("row-only capture");
    let mine: HashSet<String> = written.iter().take(2).map(|d| d.id.clone()).collect();
    let all: HashSet<String> = written.iter().map(|d| d.id.clone()).collect();

    // No job covers any of them, yet the lane is owed and reads as draining.
    let owed_before = coord.encode_unqueued_owed(&handle).expect("owed");
    assert!(owed_before >= all.len(), "every captured drawer is owed; got {owed_before}");
    let lane = encode_lane(&coord, &handle);
    assert_eq!(lane.pending, owed_before, "pending is the unqueued count while the queue is empty");
    assert!(lane.is_draining());
    assert!(
        !DrainStatus::encode_settled(&coord.drain_statuses_at(&handle, NOW).unwrap()),
        "a finisher keyed on the encode lane must not settle with drawers unindexed and unqueued"
    );

    // A sweep scoped to this call's drawers returns jobs for exactly those.
    let (_, jobs, _, _) = coord
        .sweep_reindex_missing(&handle, Some(&mine), NOW)
        .expect("scoped sweep")
        .expect("corpus registered");
    let job_ids: HashSet<String> = jobs.iter().map(|(job, _)| job.content_id.clone()).collect();
    assert_eq!(job_ids, mine);

    // The unscoped sweep covers every unindexed drawer, the captured four included.
    let (corpus, jobs, _, _) = coord
        .sweep_reindex_missing(&handle, None, NOW)
        .expect("unscoped sweep")
        .expect("corpus registered");
    let job_ids: HashSet<String> = jobs.iter().map(|(job, _)| job.content_id.clone()).collect();
    assert!(all.is_subset(&job_ids));
    assert_eq!(job_ids.len(), owed_before, "the sweep returns exactly the owed drawers");

    // Queue them and let the drain run: the owed count falls to zero.
    corpus.enqueue_change_batch(&jobs).expect("enqueue");
    coord.await_encode_drain(&handle).expect("drain");
    assert_eq!(coord.encode_unqueued_owed(&handle).expect("owed"), 0);
    assert!(DrainStatus::encode_settled(&coord.drain_statuses_at(&handle, NOW).unwrap()));
}

#[test]
fn a_mid_close_handle_owes_zero() {
    let (mut coord, handle) = provision();
    coord
        .capture_batch(&handle, vec![frame("Vanadium pressure vessel weld log from Lausanne.")], NOW)
        .expect("row-only capture");

    // Close drops the registry entry; putting the Corpus back leaves the
    // mid-close state: a Corpus registered with no registry entry.
    let corpus = coord.corpus_for(&handle).expect("corpus registered");
    coord.close(&handle).expect("close");
    coord.register_corpus(&handle, corpus).expect("re-register corpus");

    let mid_close = coord.encode_unqueued_owed(&handle);
    assert!(matches!(mid_close, Ok(0)), "got {mid_close:?}");
}
