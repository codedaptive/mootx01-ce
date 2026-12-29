// Shared setup for the standing-signal parity pieces: the transient signals
// queue, the no-op scheduler, the empty VectorStore and the fire helper.

use std::sync::Arc;

use genius_locus_kit::{
    SchedulerNoopDispatcher, SchedulerSignalTrigger as SignalTrigger, SerialLaneScheduler,
};
use persistence_kit::inmemory::InMemoryStorage;
use queuekit::{PersistenceKitBackend, QueueBackend, QueueKit};
use substrate_types::hlc::HLCGenerator;
use synapsekit::VectorStore;

pub(super) const T0_NANOS: i64 = 1_700_000_000_000_000_000;
const NANOS_PER_SEC: i64 = 1_000_000_000;
/// T0_NANOS in epoch milliseconds: the unit the coordinator's propose verb stores filed_at in.
pub(super) const T0_MILLIS: i64 = T0_NANOS / 1_000_000;
/// Epoch milliseconds (R-265): T0_MILLIS. Passed to `InMemoryDrawerStore::new` as the
/// store's manifest stamp (`open_estate_shared`) and to `coord.capture` (`capture_one`).
/// `coord.open` takes the zoom window (0, 100) and does not receive this value.
pub(super) const CAPTURE_NOW_MS: i64 = T0_MILLIS;

/// Build a transient in-memory signals queue for tests. See scheduler_parity/support.rs
/// for the rationale. Fixed store UUID for determinism.
pub(super) fn inmem_signals_queue() -> (QueueKit<Box<dyn QueueBackend>>, HLCGenerator) {
    let store_id = uuid::Uuid::from_u128(0x5348_4544_5545_5245_0000_0000_0000_0002);
    let storage = std::sync::Arc::new(InMemoryStorage::with_estate(store_id));
    PersistenceKitBackend::open_schema(storage.as_ref())
        .expect("InMemoryStorage open_schema cannot fail");
    let backend = PersistenceKitBackend::new(storage);
    let queue: QueueKit<Box<dyn QueueBackend>> =
        QueueKit::new(Box::new(backend) as Box<dyn QueueBackend>);
    (queue, HLCGenerator::new(1))
}

pub(super) fn make_scheduler() -> SerialLaneScheduler<SchedulerNoopDispatcher> {
    let (queue, hlc) = inmem_signals_queue();
    SerialLaneScheduler::new(
        "estate-signals-parity".to_string(),
        SchedulerNoopDispatcher,
        queue,
        None,
        hlc,
    )
}

/// Open a fresh in-memory VectorStore for tests that need a VectorStore
/// but do not require pre-populated vectors. Uses VectorStore::open to
/// apply the vectors schema, consistent with rag_wiring_parity/support.rs.
/// Mirrors Swift's `makeEmptyVectorStore()`.
pub(super) fn make_empty_vector_store() -> Arc<VectorStore> {
    let storage = Arc::new(InMemoryStorage::with_estate(uuid::Uuid::new_v4()));
    Arc::new(VectorStore::open(storage).expect("VectorStore::open"))
}

/// Tick a hair past `cadence + t0` so the interval trigger is
/// unambiguously due. Mirrors Swift's `firstFireTime(after:)`.
pub(super) fn first_fire_nanos(cadence_seconds: u64) -> i64 {
    T0_NANOS + (cadence_seconds as i64 + 1) * NANOS_PER_SEC
}

/// Register one signal, tick past its cadence, and return its
/// resulting `SignalReport`. Mirrors the `registerAndFire` helper in
/// `StandingSignalsTests.swift`.
pub(super) fn fire(spec: genius_locus_kit::SchedulerSignalSpec) -> genius_locus_kit::SchedulerSignalReport {
    let cadence = match &spec.trigger {
        SignalTrigger::Interval { seconds } => seconds.as_secs(),
        _ => panic!("default specs are interval-driven"),
    };
    let mut scheduler = make_scheduler();
    let id = scheduler.register(spec, T0_NANOS);
    scheduler.tick(first_fire_nanos(cadence)).expect("tick");
    scheduler
        .report()
        .into_iter()
        .find(|r| r.signal_id == id)
        .expect("registered signal appears in the report")
}
