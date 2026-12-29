// codechi:test rit
// encode_owed_cache_tests.rs — the drain-status poll does not read every
// drawer page on each call.
//
// The unqueued-owed count behind the `corpus_encode` lane runs a drawer count
// whose predicates no index answers, so a status poll computes it only when
// the encode queue is empty, and reuses it while it is younger than
// ENCODE_OWED_CACHE_TTL and the indexed and blocked counts are unchanged.
//
// Swift twin: EncodeOwedCacheTests.swift.

use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use corpus_kit::corpus::EmbeddingModelConfig;
use genius_locus_kit::coordinator::{
    DrainStatus, EstateCoordinator, EstateKind, EstateLifetime, EstateProvisionParams, SyncMode,
    ENCODE_OWED_CACHE_TTL,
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
/// manual clock the test advances.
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
fn a_non_empty_queue_skips_the_drawer_count() {
    let (coord, handle, _clock) = provision();
    let before = coord.owed_count_calls();
    for (pending, in_flight) in [(3, 0), (0, 2), (1, 1)] {
        let owed = coord
            .encode_unqueued_owed_for_status(&handle, pending, in_flight, 0, 0)
            .expect("owed");
        assert_eq!(owed, 0, "a queued lane reports no extra owed count");
    }
    assert_eq!(coord.owed_count_calls(), before, "no drawer count while jobs are queued");
}

#[test]
fn an_empty_queue_counts_at_most_once_per_ttl() {
    let (coord, handle, clock) = provision();
    let first = encode_lane(&coord, &handle);
    assert_eq!(coord.owed_count_calls(), 1);
    assert!(first.pending >= 4, "owed drawers show as pending");
    encode_lane(&coord, &handle);
    encode_lane(&coord, &handle);
    assert_eq!(coord.owed_count_calls(), 1, "polls inside the TTL reuse the count");

    *clock.lock().unwrap() = ENCODE_OWED_CACHE_TTL + Duration::from_secs(1);
    encode_lane(&coord, &handle);
    assert_eq!(coord.owed_count_calls(), 2, "an aged count is recomputed");
}

#[test]
fn queue_activity_invalidates_the_cache_and_owed_drawers_keep_the_lane_unsettled() {
    let (coord, handle, _clock) = provision();
    encode_lane(&coord, &handle);
    assert_eq!(coord.owed_count_calls(), 1);

    // A poll that saw a busy queue drops the cached count ...
    coord.encode_unqueued_owed_for_status(&handle, 2, 0, 0, 0).expect("busy");
    // ... so the first poll after the queue empties counts again.
    let lane = encode_lane(&coord, &handle);
    assert_eq!(coord.owed_count_calls(), 2, "non-zero to zero recomputes");
    assert!(lane.is_draining(), "owed drawers keep the lane draining");
    assert!(!DrainStatus::encode_settled(&coord.drain_statuses_at(&handle, NOW).unwrap()));
}
