// codechi:test rit
//! governor_signals_lane_tests.rs — R-271: a failed signals-lane mint.
//!
//! The governor mints its standing-signals lane through GeniusLocusKit's
//! `SerialLaneScheduler::for_estate`, which returns a Result. Ruling R-271: on
//! `Err` the governor logs the error, mints nothing, and retries on a later tick.
//! A failed queue sibling must not leave a lane running on a transient in-memory
//! queue, because that queue would hold signal work that no estate keeps.
//!
//! The failure is planted by making the queue sibling path a directory, so SQLite
//! cannot open it. This is the same planting GeniusLocusKit's `for_estate` tests use.
//!
//! Each test uses its own scratch directory under the system temp dir, removed on
//! drop, and holds `serial::shared()` because the governor reaches Intellectus.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::{Duration, SystemTime};

use genius_locus_kit::coordinator::EstateCoordinator;
use genius_locus_kit::handle::EstateHandle;
use genius_locus_kit::{
    SchedulerConcurrencyPolicy, SchedulerError, SchedulerResourceCostEstimate, SchedulerSignalContext,
    SchedulerSignalEmission, SchedulerSignalSpec, SchedulerSignalTrigger,
};
use locus_kit::drawer_store::DrawerStore as LocusDrawerStore;
use locus_kit::drawer_store_sqlite::SqliteDrawerStore;
use locus_kit::estate_types::OwnerCredentials;
use persistence_kit::{BackendConfiguration, Storage};
use uuid::Uuid;

use neuron_kit::autonomic_governor::AutonomicGovernor;

/// Epoch seconds the SQLite estate manifest is stamped with on first open.
const NOW_SEC: i64 = 1_700_000_000;

/// A throwaway directory under the system temp dir. Dropped with the test, so a
/// failing assertion still removes the SQLite files it created.
struct ScratchDir(PathBuf);

impl ScratchDir {
    /// A fresh, empty directory whose name carries `label` and a random suffix.
    fn new(label: &str) -> Self {
        let path = std::env::temp_dir().join(format!("neuron-kit-{label}-{}", Uuid::new_v4()));
        std::fs::create_dir_all(&path).expect("create scratch dir");
        ScratchDir(path)
    }

    /// The path of `name` inside this directory, as a string for the estate opener.
    fn file(&self, name: &str) -> String {
        self.0.join(name).to_string_lossy().into_owned()
    }
}

impl Drop for ScratchDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// Opens an SQLite estate at `path` through a fresh coordinator. Returns the
/// coordinator and handle as the governor takes them, and the estate's backing
/// storage, which the test reads the queue sibling location from.
fn make_sqlite_estate(
    path: &str,
) -> (
    Arc<Mutex<EstateCoordinator>>,
    EstateHandle,
    Arc<dyn Storage>,
) {
    let sqlite = SqliteDrawerStore::from_path(path, NOW_SEC, None, 5.0)
        .expect("SQLite estate must open");
    let storage = sqlite
        .storage()
        .expect("a SQLite estate exposes its backing storage");
    let store: Arc<dyn LocusDrawerStore> = Arc::new(sqlite);
    let mut coord = EstateCoordinator::new();
    let handle = coord
        .open(Arc::clone(&store), OwnerCredentials::new("signals-lane-r271"), 0, 100)
        .expect("estate open");
    (Arc::new(Mutex::new(coord)), handle, storage)
}

/// The queue sibling's file path, as the estate's own configuration names it.
fn queue_sibling_path(storage: &dyn Storage) -> PathBuf {
    let sibling = storage
        .configuration()
        .queue_sibling("queue.sqlite")
        .expect("a SQLite estate has a queue sibling");
    match sibling.backend {
        BackendConfiguration::Sqlite { path, .. } => PathBuf::from(path),
        _ => panic!("the queue sibling of a SQLite estate must itself be SQLite"),
    }
}

/// Governor configured for deterministic tests: topology and pool-reduce duties
/// are disabled, and the pool paths point at `/dev/null`, so a tick is purely
/// the dreaming, maintenance and scheduler work this file exercises.
fn make_governor(
    coord: Arc<Mutex<EstateCoordinator>>,
    handle: EstateHandle,
) -> AutonomicGovernor {
    AutonomicGovernor::new_for_testing_with_pool(
        coord,
        handle,
        u64::MAX,
        None,
        u64::MAX,
        PathBuf::from("/dev/null"),
        PathBuf::from("/dev/null"),
    )
}

/// A signal with an Event trigger whose emit writes nothing. These tests need the
/// lane minted and the registration recorded, not any emission.
fn quiet_event_signal(name: &str) -> SchedulerSignalSpec {
    SchedulerSignalSpec {
        name: name.to_string(),
        trigger: SchedulerSignalTrigger::Event { name: name.to_string() },
        resource_cost: SchedulerResourceCostEstimate::ZERO,
        freshness_target: Duration::from_secs(60),
        concurrency_policy: SchedulerConcurrencyPolicy::Single,
        emit: Arc::new(|_ctx: &SchedulerSignalContext| -> Vec<SchedulerSignalEmission> {
            Vec::new()
        }),
    }
}

/// Obstructs the queue sibling by creating a directory at its file path. SQLite
/// cannot open a directory, so the lane's queue open fails at the first mint.
fn obstruct_queue_sibling(storage: &dyn Storage) -> PathBuf {
    let path = queue_sibling_path(storage);
    std::fs::create_dir_all(&path).expect("obstruct the queue sibling");
    path
}

/// Removes the obstruction planted by `obstruct_queue_sibling`.
fn clear_obstruction(path: &Path) {
    std::fs::remove_dir_all(path).expect("clear the queue sibling obstruction");
}

/// An unregistered governor has no signals work and must not mint a lane to tick
/// or sweep. This mirrors the access surface's benign-skip contract in-zone.
#[test]
fn r271_unregistered_governor_ticks_without_minting_a_lane() {
    let _guard = crate::serial::shared();
    let dir = ScratchDir::new("r271-unregistered");
    let (coord, handle, _storage) = make_sqlite_estate(&dir.file("estate.sqlite"));
    let mut gov = make_governor(coord, handle);
    let now = SystemTime::UNIX_EPOCH
        + Duration::from_secs(u64::try_from(NOW_SEC).expect("positive test epoch"));

    for tick_at in [now, now + Duration::from_secs(30)] {
        let report = gov.tick(tick_at);
        assert!(
            !report.signals_ticked,
            "without any registration a tick must not mint or drive a signals lane"
        );
        assert_eq!(gov.open_signal_count(), 0);
    }
}

/// Replaying two pending specs preserves both public IDs, including their use
/// for request-fire and unregister after GLK assigns its own lane IDs.
#[test]
fn r271_replay_preserves_caller_ids_for_status_fire_and_unregister() {
    let _guard = crate::serial::shared();
    let dir = ScratchDir::new("r271-caller-ids");
    let (coord, handle, storage) = make_sqlite_estate(&dir.file("estate.sqlite"));
    let obstruction = obstruct_queue_sibling(storage.as_ref());
    let mut gov = make_governor(coord, handle);
    let now = SystemTime::UNIX_EPOCH
        + Duration::from_secs(u64::try_from(NOW_SEC).expect("positive test epoch"));
    let a = gov.register_standing_signal(quiet_event_signal("r271-a"), now);
    let b = gov.register_standing_signal(quiet_event_signal("r271-b"), now);
    assert_ne!(a, b);
    assert_eq!(gov.open_signal_count(), 0);
    assert!(gov.signal_status().is_empty());

    clear_obstruction(&obstruction);
    let later = now + Duration::from_secs(30);
    let report = gov.tick(later);
    assert!(report.signals_ticked, "recovery must drive the lane on the minting tick");
    assert_eq!(gov.open_signal_count(), 2);
    let ids: BTreeSet<_> = gov.signal_status().into_iter().map(|status| status.signal_id).collect();
    assert_eq!(ids, BTreeSet::from([a.clone(), b.clone()]));
    assert!(gov.signal_request_fire(&a, later).is_ok());
    assert!(gov.unregister_standing_signal(&a));
    let remaining: Vec<_> = gov.signal_status().into_iter().map(|status| status.signal_id).collect();
    assert_eq!(remaining, vec![b]);
}

/// A caller cannot request-fire a pending registration, and the request must
/// leave the obstructed queue sibling untouched rather than mint a replacement.
#[test]
fn r271_pending_request_fire_returns_not_registered_without_minting() {
    let _guard = crate::serial::shared();
    let dir = ScratchDir::new("r271-pending-fire");
    let (coord, handle, storage) = make_sqlite_estate(&dir.file("estate.sqlite"));
    let obstruction = obstruct_queue_sibling(storage.as_ref());
    let marker = obstruction.join("must-remain");
    std::fs::write(&marker, b"not-a-queue").expect("mark the obstruction");
    let mut gov = make_governor(coord, handle);
    let now = SystemTime::UNIX_EPOCH
        + Duration::from_secs(u64::try_from(NOW_SEC).expect("positive test epoch"));
    let pending = gov.register_standing_signal(quiet_event_signal("r271-pending-fire"), now);

    assert!(matches!(
        gov.signal_request_fire(&pending, now),
        Err(SchedulerError::SignalNotRegistered(id)) if id == pending
    ));
    assert_eq!(gov.open_signal_count(), 0);
    assert!(gov.signal_status().is_empty());
    assert!(obstruction.is_dir(), "request-fire must leave the sibling obstructed");
    assert_eq!(std::fs::read(&marker).expect("obstruction marker survives"), b"not-a-queue");

    clear_obstruction(&obstruction);
}

// ---------------------------------------------------------------------------
// R-271 vectors
// ---------------------------------------------------------------------------

/// R-271: a failed `for_estate` mints no lane. With the queue sibling obstructed,
/// registering a signal leaves the governor with no scheduler, and a later tick
/// still mints none. A build that degrades to an in-memory lane fails here.
#[test]
fn r271_unopenable_queue_sibling_mints_no_lane() {
    let _guard = crate::serial::shared();
    let dir = ScratchDir::new("r271-mint");
    let (coord, handle, storage) = make_sqlite_estate(&dir.file("estate.sqlite"));
    let obstruction = obstruct_queue_sibling(storage.as_ref());
    let mut gov = make_governor(coord, handle);
    let now = SystemTime::now();

    let _ = gov.register_standing_signal(quiet_event_signal("r271-probe"), now);
    assert_eq!(
        gov.open_signal_count(),
        0,
        "R-271: a failed lane mint must leave no scheduler, so no signal is counted"
    );
    assert!(
        gov.signal_status().is_empty(),
        "R-271: a failed lane mint must leave no signal in the status report"
    );

    let _ = gov.tick(now);
    assert_eq!(
        gov.open_signal_count(),
        0,
        "R-271: a tick with the queue sibling still obstructed must not mint a lane"
    );

    clear_obstruction(&obstruction);
}

/// R-271 retry: once the queue sibling opens, the recovering tick mints the lane
/// and replays pending registrations in order, preserving the caller's IDs.
/// The registration made while obstructed and a post-recovery registration must
/// both be visible on the working lane.
#[test]
fn r271_lane_mints_once_the_queue_sibling_opens() {
    let _guard = crate::serial::shared();
    let dir = ScratchDir::new("r271-retry");
    let (coord, handle, storage) = make_sqlite_estate(&dir.file("estate.sqlite"));
    let obstruction = obstruct_queue_sibling(storage.as_ref());
    let mut gov = make_governor(coord, handle);
    let now = SystemTime::now();
    let first = gov.register_standing_signal(quiet_event_signal("r271-first"), now);

    clear_obstruction(&obstruction);
    let later = now + Duration::from_secs(30);
    let _ = gov.tick(later);
    assert!(
        gov.signal_status().iter().any(|report| report.signal_id == first),
        "R-271: the recovering tick must replay the pending registration with its caller ID"
    );
    let second = gov.register_standing_signal(quiet_event_signal("r271-second"), later);

    assert!(
        gov.signal_status().iter().any(|report| report.signal_id == second),
        "R-271: once the queue sibling opens, a registration must reach a working lane"
    );
}

/// R-271 ghost guard: a registration made while obstructed and unregistered
/// before recovery must not reappear when the lane is minted later.
#[test]
fn r271_unregistered_signal_does_not_return_when_the_lane_mints() {
    let _guard = crate::serial::shared();
    let dir = ScratchDir::new("r271-ghost");
    let (coord, handle, storage) = make_sqlite_estate(&dir.file("estate.sqlite"));
    let obstruction = obstruct_queue_sibling(storage.as_ref());
    let mut gov = make_governor(coord, handle);
    let now = SystemTime::now();
    let ghost = gov.register_standing_signal(quiet_event_signal("r271-ghost"), now);
    let _ = gov.unregister_standing_signal(&ghost);

    clear_obstruction(&obstruction);
    let later = now + Duration::from_secs(30);
    let _ = gov.tick(later);
    let live = gov.register_standing_signal(quiet_event_signal("r271-live"), later);

    let statuses = gov.signal_status();
    assert!(
        statuses.iter().any(|report| report.signal_id == live),
        "R-271: the post-recovery registration must be visible"
    );
    assert!(
        !statuses.iter().any(|report| report.signal_id == ghost),
        "R-271: an unregistered signal must not come back when the lane mints"
    );
}
