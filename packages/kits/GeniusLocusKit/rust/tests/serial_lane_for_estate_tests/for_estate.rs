// codechi:test rit
// Vectors 1, 2, 3 and 9: the lane `SerialLaneScheduler::for_estate` mints for
// a SQLite estate, for an in-memory estate, and for an unopenable queue sibling.

use std::sync::Arc;

use genius_locus_kit::{
    EstateCoordinator, QueueOpenStep, SchedulerError, SchedulerNoopDispatcher, SerialLaneScheduler,
};
use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
use locus_kit::estate_types::OwnerCredentials;

use super::support::{open_sqlite_estate, queue_sibling_path, signal_job, signals, NOW_SEC};
use crate::scratch::ScratchDir;

// ── Vector 1 ─────────────────────────────────────────────────────────────────

/// Vector 1. A SQLite estate mints a lane that holds a drain lease, and the
/// estate's queue sibling file exists once the lane is minted.
#[test]
fn for_estate_sqlite_builds_lane_at_queue_sibling_with_lease() {
    let scratch = ScratchDir::new("for-estate-sqlite");
    let (coord, handle, storage) = open_sqlite_estate(&scratch.file("estate.sqlite"));

    let lane = SerialLaneScheduler::for_estate(&coord, &handle, SchedulerNoopDispatcher)
        .expect("signals lane must open");

    assert!(lane.has_drain_lease(), "a SQLite estate's lane must hold a drain lease");
    let sibling = queue_sibling_path(storage.as_ref());
    assert!(
        sibling.exists(),
        "the signals queue file must exist at the queue sibling: {}",
        sibling.display()
    );
}

// ── Vector 2 ─────────────────────────────────────────────────────────────────

/// Vector 2. A signal job enqueued on the SQLite lane is still live after the
/// lane and the coordinator are dropped, a fresh coordinator reopens the same
/// estate path, and a new lane minted from it finds the job on the signals
/// stream.
#[test]
fn for_estate_sqlite_enqueued_signal_job_survives_reminting_from_reopened_coordinator() {
    let scratch = ScratchDir::new("for-estate-reopen");
    let db = scratch.file("estate.sqlite");
    let job = signal_job("reopen-survivor-0001");

    {
        let (mut coord, handle, _storage) = open_sqlite_estate(&db);
        let lane = SerialLaneScheduler::for_estate(&coord, &handle, SchedulerNoopDispatcher)
            .expect("SQLite signals lane must open");
        lane.signals_queue().send(&job).expect("enqueue on the signals lane");
        drop(lane);
        coord.close(&handle).expect("close the estate");
        drop(coord);
    }

    let (coord, handle, _storage) = open_sqlite_estate(&db);
    let lane = SerialLaneScheduler::for_estate(&coord, &handle, SchedulerNoopDispatcher)
        .expect("signals lane must open");
    let live = lane
        .signals_queue()
        .live_jobs(&signals())
        .expect("live jobs on the signals stream");
    assert!(
        live.iter().any(|j| j.id.0 == job.id.0 && j.payload == job.payload),
        "the enqueued signal job must survive the reopen; live job ids: {:?}",
        live.iter().map(|j| j.id.0.clone()).collect::<Vec<_>>()
    );
}

// ── Vector 3 ─────────────────────────────────────────────────────────────────

/// Vector 3. An in-memory estate mints a transient lane with no drain lease,
/// and that lane's queue accepts a signals job and returns it as live.
#[test]
fn for_estate_inmemory_lease_none() {
    let store: Arc<dyn DrawerStore> = Arc::new(
        InMemoryDrawerStore::new(NOW_SEC, None).expect("in-memory estate must open"),
    );
    let mut coord = EstateCoordinator::new();
    let handle = coord
        .open(store, OwnerCredentials::new("signals-lane-inmemory"), 0, 100)
        .expect("estate open");

    let lane = SerialLaneScheduler::for_estate(&coord, &handle, SchedulerNoopDispatcher)
        .expect("signals lane must open");

    assert!(!lane.has_drain_lease(), "an in-memory estate's lane must hold no drain lease");
    let job = signal_job("inmemory-0001");
    lane.signals_queue().send(&job).expect("enqueue on the transient lane");
    let live = lane
        .signals_queue()
        .live_jobs(&signals())
        .expect("live jobs on the transient lane");
    assert!(
        live.iter().any(|j| j.id.0 == job.id.0),
        "the transient lane must hold the enqueued signal job as live"
    );
}

// ── Vector 9 ─────────────────────────────────────────────────────────────────

/// Vector 9 (R-271). A directory at the SQLite queue sibling path prevents
/// `SqliteStorage::new` from opening it. Lane minting must return a structured
/// error naming that step, not a transient in-memory lane.
#[test]
fn for_estate_sqlite_unopenable_queue_sqlite_fails_mint() {
    let scratch = ScratchDir::new("for-estate-unopenable");
    let (coord, handle, storage) = open_sqlite_estate(&scratch.file("estate.sqlite"));
    let sibling = queue_sibling_path(storage.as_ref());
    std::fs::create_dir_all(&sibling).expect("a directory must occupy the queue sibling path");

    let result = SerialLaneScheduler::for_estate(&coord, &handle, SchedulerNoopDispatcher);

    assert!(
        matches!(
            result,
            Err(SchedulerError::QueueOpenFailed {
                step: QueueOpenStep::SqliteStorageNew,
                ..
            })
        ),
        "an unopenable SQLite queue sibling must fail lane minting at SqliteStorageNew, not mint a transient lane"
    );
}
