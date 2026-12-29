// brain/scheduler/serial_lane.rs — single serial-lane executor for the
// standing-signal scheduler.
//
// Standing signals execute through one serialized lane:
// one drainer per estate, jobs applied in submission order, no parallel signal
// execution against one estate.
//
// Non-frozen SQLite estates back the signals lane with the SHARED per-estate
// `queue.sqlite`, isolated by `stream_id = "signals"`. Frozen handles and
// non-SQLite estates use a transient PersistenceKitBackend.
//
// Each emission is encoded into a `SignalJobEnvelope` payload (serde_json),
// submitted to the queue with `stream_id = "signals"`, drained via the
// stream-scoped `drain_for_stream`, processed, and replied Done.
//
// # Backend selection (`SerialLaneScheduler::for_estate`)
//
//   - Non-frozen SQLite estate → shared encrypted `queue.sqlite` beside the
//     estate + `DrainLease::new(estate_dir, "signals", owner)` + a private GC probe.
//   - Frozen handle, any non-SQLite backend (including PostgreSQL), or absent
//     storage → transient PersistenceKitBackend, with no drain lease or GC probe
//     lease. A frozen handle never derives or opens the queue sibling.
//   - A non-frozen SQLite `queue_sibling` / `SqliteStorage::new` / `open_schema` failure →
//     `SchedulerError::QueueOpenFailed`, with no replacement lane minted.
//
// # Synchronous predicates
//
//   Condition predicates are synchronous closures, so the conformance gate
//   runs without an async runtime.
//
// # Dispatcher carries `now_nanos`
//
//   The substrate uses explicit `now` parameters throughout (determinism
//   convention). The drain loop threads `now_nanos` through `apply_emission`
//   into both dispatch methods so verb calls reach a deterministic
//   coordinator path.
//
// # drain_telemetry_now
//
//   A wall-clock read is used ONLY for the QueueKit drain head-of-line age
//   telemetry (the `drain_telemetry_now()` helper). This is queue infrastructure
//   telemetry, not the deterministic signal engine, so it does not violate the
//   engine-determinism rule (which governs `apply_emission` and the dispatcher,
//   not the drain loop header).

use std::collections::HashMap;

use queuekit::DrainLease;

use crate::brain::scheduler::api::*;

mod apply_emission;
mod construction;
mod coordinator_dispatcher;
mod dispatcher;
mod drain_lane;
mod enqueue_emissions;
mod lease_probe;
#[cfg(any(test, feature = "test-seams"))]
mod noop_dispatcher;
mod registry;
mod retention;
mod signal_job_envelope;
mod signal_record;
mod signal_stream_id;
mod signals_queue;
mod tick;

pub use coordinator_dispatcher::CoordinatorDispatcher;
pub use dispatcher::Dispatcher;
#[cfg(any(test, feature = "test-seams"))]
pub use noop_dispatcher::NoopDispatcher;
pub use retention::RETENTION;
pub use signal_stream_id::SIGNAL_STREAM_ID;
pub use signals_queue::SignalsQueue;

use retention::trim_retention;
use signal_job_envelope::SignalJobEnvelope;
use signal_record::SignalRecord;
use signal_stream_id::signal_stream_id;

/// The scheduler. Owns the shared `queue.sqlite` signals lane (or a transient
/// in-memory queue on non-SQLite estates), the per-signal records, and the
/// dispatcher.
///
/// Single-threaded by construction — the caller invokes `tick` from one task at
/// a time per estate. The queue provides crash durability on non-frozen SQLite
/// estates: a job enqueued but not yet drained survives a process restart and will
/// be claimed on the next `drain_lane` pass.
pub struct SerialLaneScheduler<D: Dispatcher> {
    handle: EstateHandleID,
    dispatcher: D,
    signals: HashMap<SignalID, SignalRecord>,
    /// The QueueKit facade over the signals lane. `Box<dyn QueueBackend>`
    /// allows either a SQLite PersistenceKitBackend (durable) or an in-memory
    /// PersistenceKitBackend (transient) — selected by `for_estate` from the
    /// estate's backend configuration and frozen state, or injected through `new`.
    queue: SignalsQueue,
    /// Stream-keyed drain lease. `for_estate` supplies it only for non-frozen
    /// SQLite estates. Acquired and heartbeated per drain batch (§ DUTY_LIFECYCLE).
    /// `sweep_stale_in_flight` uses a separate probe to reclaim in-flight signal
    /// jobs only when no live, fresh lease holder remains.
    drain_lease: Option<DrainLease>,
    /// Read-only lease probe with an owner distinct from every drainer. Present
    /// only on non-frozen SQLite lanes minted by `for_estate`, never acquired or
    /// heartbeated.
    signals_probe: Option<DrainLease>,
    /// HLC for stamping signal job submissions. Derives its node identity from
    /// the estate UUID for determinism across reopens of the same estate.
    hlc: substrate_types::hlc::HLCGenerator,
    /// Drain audit trail in `(signal_id, class_tag)` pairs. The conformance gate
    /// inspects this to verify serial application order.
    drain_order_log: Vec<(SignalID, &'static str)>,
}
