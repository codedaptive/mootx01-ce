// codechi:test rit
// A unit test: deterministic, with in-memory storage, injected nanoseconds, and no database, network or clock (as GLK's own scheduler_refusal.rs, in GLK's unit group).
// Swift twin: GovernorSignalTickRefusalTests.swift.

use substrate_types::hlc::HLCGenerator;

use super::tick_signals_lane;

/// Setup for the `tick_signals_lane` tests: a signals lane over an in-memory queue with one
/// interval signal registered, in the shape of GLK's scheduler_parity.rs and scheduler_refusal.rs.
#[cfg(test)]
mod support {
    use std::sync::Arc;
    use std::time::Duration;

    use genius_locus_kit::{
        SchedulerConcurrencyPolicy, SchedulerDiagnosticReport, SchedulerNoopDispatcher,
        SchedulerResourceCostEstimate, SchedulerSignalEmission, SchedulerSignalSpec,
        SchedulerSignalTrigger, SerialLaneScheduler,
    };
    use persistence_kit::inmemory::InMemoryStorage;
    use queuekit::{PersistenceKitBackend, QueueBackend, QueueKit};
    use substrate_types::hlc::HLCGenerator;

    /// Registration instant: 2023-11-14T22:13:20Z in nanoseconds, GLK's scheduler fixture.
    pub(super) const T0_NANOS: i64 = 1_700_000_000_000_000_000;

    /// Five seconds after `T0_NANOS`, past the registered signal's one-second interval.
    pub(super) const TICK_AT_NANOS: i64 = T0_NANOS + 5_000_000_000;

    /// A signals lane stamping with `hlc`, holding one `Interval { 1s }` signal registered at
    /// `T0_NANOS` whose emit returns one diagnostic, so a tick at `TICK_AT_NANOS` must stamp.
    pub(super) fn lane_with_due_signal(hlc: HLCGenerator) -> SerialLaneScheduler<SchedulerNoopDispatcher> {
        let mut lane = SerialLaneScheduler::new(
            "estate-tick-signals-lane-test".to_string(),
            SchedulerNoopDispatcher,
            in_memory_queue(),
            None,
            hlc,
        );
        lane.register(
            SchedulerSignalSpec {
                name: "due-diagnostic".into(),
                trigger: SchedulerSignalTrigger::Interval { seconds: Duration::from_secs(1) },
                resource_cost: SchedulerResourceCostEstimate::ZERO,
                freshness_target: Duration::from_secs(60),
                concurrency_policy: SchedulerConcurrencyPolicy::Single,
                emit: Arc::new(|ctx| {
                    vec![SchedulerSignalEmission::Diagnostic(SchedulerDiagnosticReport {
                        title: "due".into(),
                        detail: "diagnostic".into(),
                        observed_at_nanos: ctx.now_nanos,
                    })]
                }),
            },
            T0_NANOS,
        );
        lane
    }

    /// A transient signals queue over in-memory PersistenceKit storage with a fixed estate id.
    fn in_memory_queue() -> QueueKit<Box<dyn QueueBackend>> {
        let storage = Arc::new(InMemoryStorage::with_estate(uuid::Uuid::from_u128(1)));
        PersistenceKitBackend::open_schema(storage.as_ref()).expect("in-memory open_schema");
        QueueKit::new(Box::new(PersistenceKitBackend::new(storage)) as Box<dyn QueueBackend>)
    }
}

use support::{lane_with_due_signal, TICK_AT_NANOS};

#[test]
fn tick_signals_lane_reports_only_successful_ticks() {
    let cases = [
        ("refused", Some(HLCGenerator::with_state(7, i64::MAX, i32::MAX)), false),
        ("ok", Some(HLCGenerator::new(1)), true),
        ("no lane", None, false),
    ];
    let mut failed = Vec::new();
    for (name, hlc, expected) in cases {
        let mut lane = hlc.map(lane_with_due_signal);
        if tick_signals_lane(lane.as_mut(), TICK_AT_NANOS) != expected {
            failed.push(name);
        }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}
