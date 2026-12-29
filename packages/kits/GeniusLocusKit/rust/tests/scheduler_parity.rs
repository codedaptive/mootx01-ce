// scheduler_parity.rs — conformance gate for the Rust standing-signals
// scheduler. Mirrors the Swift `StandingSignalSchedulerTests.swift`
// shape: registration, serial dispatch, the four emission classes,
// the event-trigger contract, and the unknown-signal error path.
//
// What this gate verifies:
//
// 1. `EMISSION_CLASS_TAGS` matches the Swift reference's ordered
//    vocabulary.
// 2. `SignalEmission.class_tag()` returns the documented strings for
//    each of the four classes.
// 3. Registering a signal produces a report whose `state` is `Idle`,
//    `emission_count == 0`, and `concurrency_policy == Single`.
// 4. Two due signals with interleaved emissions drain in a single
//    serial lane — total drain count equals the sum, and the lane
//    history records each signal's emissions in submission order.
// 5. A diagnostic emission is recorded in `recent_diagnostics`; the
//    outcome list records `DiagnosticRecorded`.
// 6. A propose emission routes through the dispatcher; with the
//    NoopDispatcher (mirroring the verb surface's substrate stub) the outcome
//    is `RoutedButVerbStubbed { verb: "propose" }`.
// 7. An associate emission routes through the dispatcher; outcome
//    `RoutedButVerbStubbed { verb: "associate" }`.
// 8. A mutate-candidate emission routes through `propose` per
//    architecture spec §11.1.
// 9. Event-trigger signals do not fire on `tick`; `request_fire`
//    advances them.
// 10. Subscribing to an unknown signal returns
//     `SchedulerError::SignalNotRegistered`.
//
// The integration program loads this file by path, so each piece names its
// file explicitly (a plain `mod` would resolve beside this file there).

#[path = "scheduler_parity/support.rs"]
mod support;
#[path = "scheduler_parity/emission_classes.rs"]
mod emission_classes;
#[path = "scheduler_parity/serial_dispatch.rs"]
mod serial_dispatch;
#[path = "scheduler_parity/verb_routing.rs"]
mod verb_routing;
#[path = "scheduler_parity/triggers.rs"]
mod triggers;
#[path = "scheduler_parity/proposal_kind.rs"]
mod proposal_kind;

pub(crate) use support::t0;
// Only the integration program (integration/scheduler_refusal.rs) names this;
// no unit piece does, so the unit program would call it unused.
#[allow(unused_imports)]
pub(crate) use support::inmem_signals_queue;
