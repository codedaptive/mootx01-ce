// encode_owed_cache_sweep_tests.rs — a corpus_encode lane read straight after a draining sweep answers 0, with no TTL wait.
// Swift twin: EncodeOwedCacheSweepTests.swift (aReadStraightAfterADrainingSweepAnswersZero).

use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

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

/// Provisions an estate with four row-only drawers (owed, never queued) and a
/// manual clock (held still: the test never advances it).
fn provision() -> (EstateCoordinator, EstateHandle, Arc<Mutex<Duration>>) {
    let storage = Arc::new(InMemoryStorage::with_estate(Uuid::new_v4()));
    let new_database = crate::new_database::new_database(storage.as_ref());
    let store: Arc<dyn DrawerStore> =
        Arc::new(InMemoryDrawerStore::with_storage(Arc::clone(&storage), NOW, None).unwrap());
    let storage_dyn: Arc<dyn Storage> = storage;
    let mut coord = EstateCoordinator::new();
    let handle = coord
        .provision(
            new_database,
            store,
            storage_dyn,
            None,
            OwnerCredentials::new("encode-owed-cache-tests"),
            EstateProvisionParams {
                estate_name: "Encode Owed Cache".to_string(),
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
    let frames: Vec<CaptureFrame> = (0..4)
        .map(|i| {
            CaptureFrame::new(
                format!("Owed cache drawer number {i} about niobium alloys."),
                CaptureChannel::Typed,
                "encode-owed-cache-tests",
                LatticeAnchor::udc("000"),
                "encode-owed-cache-tests",
                "test-model-v1",
            )
        })
        .collect();
    coord.capture_batch(&handle, frames, NOW).expect("row-only capture");
    let base = Instant::now();
    let elapsed = Arc::new(Mutex::new(Duration::ZERO));
    let seen = Arc::clone(&elapsed);
    coord.set_owed_clock(Box::new(move || base + *seen.lock().unwrap()));
    (coord, handle, elapsed)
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
fn a_read_straight_after_a_draining_sweep_answers_zero() {
    let (mut coord, handle, _clock) = provision();
    assert!(encode_lane(&coord, &handle).pending >= 4);
    assert_eq!(coord.owed_count_calls(), 1);

    let (corpus, jobs, _, _) = coord
        .sweep_reindex_missing(&handle, None, NOW)
        .expect("sweep")
        .expect("corpus registered");
    let job_ids: std::collections::HashSet<String> =
        jobs.iter().map(|(job, _)| job.content_id.clone()).collect();
    assert_eq!(job_ids.len(), 4);
    corpus.enqueue_change_batch(&jobs).expect("enqueue");
    coord.await_encode_drain(&handle).expect("drain");
    assert_eq!(
        corpus.indexed_source_ids_among(&job_ids).unwrap().len()
            + corpus.ingest_blocked_owed().unwrap(),
        4
    );

    assert_eq!(encode_lane(&coord, &handle).pending, 0);
    assert!(DrainStatus::encode_settled(&coord.drain_statuses_at(&handle, NOW).unwrap()));
}
