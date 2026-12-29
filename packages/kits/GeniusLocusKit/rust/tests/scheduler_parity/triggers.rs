// codechi:test zit
// 9 and 10: the event-trigger contract and the unknown-signal error path.

use std::sync::Arc;
use std::time::Duration;

use genius_locus_kit::{
    SchedulerConcurrencyPolicy as ConcurrencyPolicy, SchedulerDiagnosticReport as DiagnosticReport,
    SchedulerError, SchedulerResourceCostEstimate as ResourceCostEstimate,
    SchedulerSignalEmission as SignalEmission, SchedulerSignalSpec as SignalSpec,
    SchedulerSignalTrigger as SignalTrigger,
};

use super::t0;
use super::support::make_scheduler;

#[test]
fn event_trigger_only_fires_on_request() {
    let mut s = make_scheduler();
    let spec = SignalSpec {
        name: "event-trigger".into(),
        trigger: SignalTrigger::Event {
            name: "external".into(),
        },
        resource_cost: ResourceCostEstimate::ZERO,
        freshness_target: Duration::from_secs(60),
        concurrency_policy: ConcurrencyPolicy::Single,
        emit: Arc::new(|ctx| {
            vec![SignalEmission::Diagnostic(DiagnosticReport {
                title: "fired".into(),
                detail: format!("event={}", ctx.signal_id.0),
                observed_at_nanos: ctx.now_nanos,
            })]
        }),
    };
    let id = s.register(spec, t0());

    // Tick alone must NOT fire an event-trigger signal.
    s.tick(t0() + 99_000_000_000).expect("tick");
    let report = s.report().into_iter().find(|r| r.signal_id == id).unwrap();
    assert_eq!(report.emission_count, 0);

    // request_fire reaches the same enqueue/drain pipeline.
    s.request_fire(&id, t0() + 100_000_000_000).unwrap();
    let report = s.report().into_iter().find(|r| r.signal_id == id).unwrap();
    assert_eq!(report.emission_count, 1);
}

#[test]
fn subscribe_to_unknown_signal_returns_not_registered() {
    let mut s = make_scheduler();
    let bogus = genius_locus_kit::SchedulerSignalID("00000000".into());
    let err = s.subscribe(&bogus, |_| {}).unwrap_err();
    assert_eq!(err, SchedulerError::SignalNotRegistered(bogus));
}
