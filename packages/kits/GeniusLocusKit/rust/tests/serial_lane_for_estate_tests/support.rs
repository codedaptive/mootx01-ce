// Shared setup for serial_lane_for_estate_tests: the fixed epoch values, the
// signals stream and job builders, the SQLite estate opener, and the queue
// sibling and in-flight readers every vector piece uses.

use std::path::PathBuf;
use std::sync::Arc;

use genius_locus_kit::handle::EstateHandle;
use genius_locus_kit::{EstateCoordinator, SchedulerNoopDispatcher, SerialLaneScheduler};
use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_sqlite::SqliteDrawerStore;
use locus_kit::estate_types::OwnerCredentials;
use persistence_kit::{BackendConfiguration, Storage};
use queuekit::{Job, JobId, StreamId, HLC};

/// Epoch seconds the estate manifest is stamped with on first open.
pub(super) const NOW_SEC: i64 = 1_700_000_000;

/// Epoch seconds for every drain-lease heartbeat and every sweep in this file.
/// A lease written at this instant reads as fresh at the same instant.
pub(super) const NOW_EPOCH_SECS: f64 = 1_700_000_000.0;

/// The signals stream id, as the lane's own queue names it.
pub(super) fn signals() -> StreamId {
    StreamId("signals".to_string())
}

/// A signals-stream job with a fixed id, so a test can find it again by id.
pub(super) fn signal_job(id: &str) -> Job {
    Job {
        id: JobId(id.to_string()),
        stream_id: signals(),
        submitted_at: HLC { physical_time: 1_700_000_000_000, logical_count: 0, node_id: 1 },
        priority: 50,
        payload: format!("payload-{id}").into_bytes(),
        extensions: serde_json::Map::new(),
    }
}

/// Open a SQLite estate at `path` through a fresh coordinator. Returns the
/// coordinator, its handle, and the estate's backing storage, which the test
/// reads the queue sibling's location from.
pub(super) fn open_sqlite_estate(path: &str) -> (EstateCoordinator, EstateHandle, Arc<dyn Storage>) {
    let store = SqliteDrawerStore::from_path(path, NOW_SEC, None, 5.0)
        .expect("SQLite estate must open");
    let storage = store.storage().expect("a SQLite estate exposes its backing storage");
    let store: Arc<dyn DrawerStore> = Arc::new(store);
    let mut coord = EstateCoordinator::new();
    let handle = coord
        .open(store, OwnerCredentials::new("signals-lane"), 0, 100)
        .expect("estate open");
    (coord, handle, storage)
}

/// The queue sibling's file path, as the estate's own configuration names it.
pub(super) fn queue_sibling_path(storage: &dyn Storage) -> PathBuf {
    let sibling = storage
        .configuration()
        .queue_sibling("queue.sqlite")
        .expect("a SQLite estate has a queue sibling");
    match sibling.backend {
        BackendConfiguration::Sqlite { path, .. } => PathBuf::from(path),
        _ => panic!("the queue sibling of a SQLite estate must itself be SQLite"),
    }
}

/// The number of in-flight ("cur") rows on the signals stream.
pub(super) fn in_flight(lane: &SerialLaneScheduler<SchedulerNoopDispatcher>) -> usize {
    lane.signals_queue()
        .in_flight_count_for_stream(&signals())
        .expect("in-flight count on the signals stream")
}
