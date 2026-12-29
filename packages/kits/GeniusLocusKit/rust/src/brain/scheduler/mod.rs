// brain/scheduler/mod.rs — standing-signals scheduler. Re-exports the
// public surface used by the conformance gate in `tests/scheduler_parity.rs`.

pub mod api;
pub mod schedule;
pub mod serial_lane;

pub use api::{
    trigger_tag, AssociationFrame, ConcurrencyPolicy, ConditionPredicate, DiagnosticReport,
    MutationKind, ProposalFrame, ProposalKind, ResourceCostEstimate, SignalContext, SignalEmission,
    SignalID, SignalReport, SignalRouteOutcome, SignalSpec, SignalState, SignalTrigger,
    SubscriptionID, EMISSION_CLASS_TAGS,
};
pub use schedule::{QueueOpenStep, SchedulerError};
pub use serial_lane::{CoordinatorDispatcher, Dispatcher, SerialLaneScheduler, SIGNAL_STREAM_ID};
// Test-only stub dispatcher — compiled out of production (see serial_lane/noop_dispatcher.rs).
// Reachable from integration tests via the `test-seams` feature.
#[cfg(any(test, feature = "test-seams"))]
pub use serial_lane::NoopDispatcher;
