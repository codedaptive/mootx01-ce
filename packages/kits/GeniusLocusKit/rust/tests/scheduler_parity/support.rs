// Shared setup for the scheduler conformance gate: the in-memory signals
// queue, the scheduler under test and the fixed start time.

use genius_locus_kit::{SchedulerNoopDispatcher, SerialLaneScheduler};
use persistence_kit::inmemory::InMemoryStorage;
use queuekit::{PersistenceKitBackend, QueueBackend, QueueKit};
use substrate_types::hlc::HLCGenerator;

/// Build a transient in-memory signals queue for tests that do not need crash
/// durability. The fixed estate UUID keeps the engine deterministic (no random
/// minting per test run). The queue has the shape `SerialLaneScheduler::for_estate`
/// mints for a non-SQLite estate: a transient in-memory queue keyed by an estate
/// id (here a fixed one). The HLC node id is fixed at 1, where `for_estate`
/// derives it from the estate UUID; the caller supplies the drain lease.
pub(crate) fn inmem_signals_queue() -> (QueueKit<Box<dyn QueueBackend>>, HLCGenerator) {
    let store_id = uuid::Uuid::from_u128(0x5348_4544_5545_5245_0000_0000_0000_0001);
    let storage = std::sync::Arc::new(InMemoryStorage::with_estate(store_id));
    PersistenceKitBackend::open_schema(storage.as_ref())
        .expect("InMemoryStorage open_schema cannot fail");
    let backend = PersistenceKitBackend::new(storage);
    let queue: QueueKit<Box<dyn QueueBackend>> =
        QueueKit::new(Box::new(backend) as Box<dyn QueueBackend>);
    let hlc = HLCGenerator::new(1);
    (queue, hlc)
}

pub(super) fn make_scheduler() -> SerialLaneScheduler<SchedulerNoopDispatcher> {
    let (queue, hlc) = inmem_signals_queue();
    SerialLaneScheduler::new("estate-parity-test".to_string(), SchedulerNoopDispatcher, queue, None, hlc)
}

pub(crate) fn t0() -> i64 {
    // 2023-11-14T22:13:20Z, matching the Swift fixture's 1_700_000_000
    // seconds-since-epoch — expressed in nanoseconds so the Rust gate
    // compares against the integer scale the scheduler uses.
    1_700_000_000_000_000_000
}
