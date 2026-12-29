// codechi:test rit
// Vector 6 (K-327): a lane built with `new` carries no GC probe, so its sweep
// reclaims nothing.

use std::sync::Arc;

use genius_locus_kit::{SchedulerNoopDispatcher, SerialLaneScheduler};
use persistence_kit::{BackendConfiguration, EstateConfiguration, SqliteStorage, Storage};
use queuekit::{PersistenceKitBackend, QueueBackend, QueueKit};
use substrate_types::hlc::HLCGenerator;
use uuid::Uuid;

use super::support::{in_flight, signal_job, signals, NOW_EPOCH_SECS};
use crate::scratch::ScratchDir;

// ── Vector 6 ─────────────────────────────────────────────────────────────────

/// Vector 6 (K-327). A lane built with `new` has no probe, so a stale signals
/// row on its queue is not reclaimed. The queue here is a real SQLite file,
/// the case the sweep would otherwise act on, and the sweep returns 0 with the
/// row still in flight.
#[test]
fn k327_sweep_stale_in_flight_on_lane_built_with_new_is_noop() {
    let scratch = ScratchDir::new("k327-new-lane");
    let cfg = EstateConfiguration::new(
        Uuid::new_v4(),
        BackendConfiguration::Sqlite {
            path: scratch.file("queue.sqlite"),
            busy_timeout_secs: 5.0,
        },
    );
    let storage: Arc<dyn Storage> =
        Arc::new(SqliteStorage::new(cfg).expect("SQLite queue must open"));
    PersistenceKitBackend::open_schema(storage.as_ref()).expect("queue open_schema must succeed");
    let queue: QueueKit<Box<dyn QueueBackend>> =
        QueueKit::new(Box::new(PersistenceKitBackend::new(storage)));
    let lane = SerialLaneScheduler::new(
        "k327-new-lane".to_string(),
        SchedulerNoopDispatcher,
        queue,
        None,
        HLCGenerator::new(1),
    );
    let job = signal_job("k327-new-0001");
    lane.signals_queue().send(&job).expect("enqueue on the explicit queue");
    let claimed = lane
        .signals_queue()
        .drain_for_stream(&signals(), 10, NOW_EPOCH_SECS)
        .expect("claim the signals row");
    assert_eq!(claimed.len(), 1, "the enqueued row must be claimed");

    assert_eq!(
        lane.sweep_stale_in_flight(NOW_EPOCH_SECS),
        0,
        "a lane built with new has no probe and must reclaim nothing"
    );
    assert_eq!(in_flight(&lane), 1, "the row must stay in flight on a lane built with new");
}
