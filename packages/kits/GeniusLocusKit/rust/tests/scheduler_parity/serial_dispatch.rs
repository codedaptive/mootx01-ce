// codechi:test zit
// 3-5: registration status, serial dispatch of due signals, and diagnostics.

use std::sync::Arc;
use std::time::Duration;

use genius_locus_kit::{
    SchedulerConcurrencyPolicy as ConcurrencyPolicy, SchedulerDiagnosticReport as DiagnosticReport,
    SchedulerResourceCostEstimate as ResourceCostEstimate, SchedulerSignalEmission as SignalEmission,
    SchedulerSignalRouteOutcome as SignalRouteOutcome, SchedulerSignalSpec as SignalSpec,
    SchedulerSignalState as SignalState, SchedulerSignalTrigger as SignalTrigger,
};

use super::t0;
use super::support::make_scheduler;

#[test]
fn registered_signal_appears_in_status() {
    let mut s = make_scheduler();
    let spec = SignalSpec {
        name: "vector-similarity-test".into(),
        trigger: SignalTrigger::Interval {
            seconds: Duration::from_secs(30),
        },
        resource_cost: ResourceCostEstimate::ZERO,
        freshness_target: Duration::from_secs(60),
        concurrency_policy: ConcurrencyPolicy::Single,
        emit: Arc::new(|_| vec![]),
    };
    let id = s.register(spec, t0());
    let reports = s.report();
    assert_eq!(reports.len(), 1);
    assert_eq!(reports[0].signal_id, id);
    assert_eq!(reports[0].name, "vector-similarity-test");
    assert_eq!(reports[0].trigger_tag, "interval");
    assert_eq!(reports[0].state, SignalState::Idle);
    assert_eq!(reports[0].emission_count, 0);
    assert_eq!(reports[0].concurrency_policy, ConcurrencyPolicy::Single);
}

#[test]
fn two_due_signals_dispatch_serially_in_one_lane() {
    let mut s = make_scheduler();
    let alpha_spec = SignalSpec {
        name: "alpha".into(),
        trigger: SignalTrigger::Interval {
            seconds: Duration::from_secs(30),
        },
        resource_cost: ResourceCostEstimate::ZERO,
        freshness_target: Duration::from_secs(60),
        concurrency_policy: ConcurrencyPolicy::Single,
        emit: Arc::new(|ctx| {
            vec![
                SignalEmission::Diagnostic(DiagnosticReport {
                    title: "alpha.1".into(),
                    detail: "first".into(),
                    observed_at_nanos: ctx.now_nanos,
                }),
                SignalEmission::Diagnostic(DiagnosticReport {
                    title: "alpha.2".into(),
                    detail: "second".into(),
                    observed_at_nanos: ctx.now_nanos,
                }),
            ]
        }),
    };
    let beta_spec = SignalSpec {
        name: "beta".into(),
        trigger: SignalTrigger::Interval {
            seconds: Duration::from_secs(30),
        },
        resource_cost: ResourceCostEstimate::ZERO,
        freshness_target: Duration::from_secs(60),
        concurrency_policy: ConcurrencyPolicy::Single,
        emit: Arc::new(|ctx| {
            vec![SignalEmission::Diagnostic(DiagnosticReport {
                title: "beta.1".into(),
                detail: "first".into(),
                observed_at_nanos: ctx.now_nanos,
            })]
        }),
    };
    let alpha = s.register(alpha_spec, t0());
    let beta = s.register(beta_spec, t0());

    // Advance past both signals' first-due window. 31 seconds in
    // nanoseconds.
    s.tick(t0() + 31_000_000_000).expect("tick");

    let history = s.drain_history();
    assert_eq!(history.len(), 3);
    let alpha_count = history.iter().filter(|(id, _)| id == &alpha).count();
    let beta_count = history.iter().filter(|(id, _)| id == &beta).count();
    assert_eq!(alpha_count, 2);
    assert_eq!(beta_count, 1);

    let reports = s.report();
    let alpha_report = reports.iter().find(|r| r.signal_id == alpha).unwrap();
    let beta_report = reports.iter().find(|r| r.signal_id == beta).unwrap();
    assert_eq!(alpha_report.emission_count, 2);
    assert_eq!(beta_report.emission_count, 1);
    assert_eq!(alpha_report.state, SignalState::LastRan);
    assert_eq!(beta_report.state, SignalState::LastRan);
}

#[test]
fn diagnostic_emission_is_recorded_in_status() {
    let mut s = make_scheduler();
    let spec = SignalSpec {
        name: "diag-emitter".into(),
        trigger: SignalTrigger::Interval {
            seconds: Duration::from_secs(1),
        },
        resource_cost: ResourceCostEstimate::ZERO,
        freshness_target: Duration::from_secs(60),
        concurrency_policy: ConcurrencyPolicy::Single,
        emit: Arc::new(|ctx| {
            vec![SignalEmission::Diagnostic(DiagnosticReport {
                title: "first".into(),
                detail: "details".into(),
                observed_at_nanos: ctx.now_nanos,
            })]
        }),
    };
    let id = s.register(spec, t0());
    s.tick(t0() + 5_000_000_000).expect("tick");
    let report = s.report().into_iter().find(|r| r.signal_id == id).unwrap();
    assert_eq!(
        report.recent_outcomes,
        vec![SignalRouteOutcome::DiagnosticRecorded]
    );
    assert_eq!(report.recent_diagnostics.len(), 1);
    assert_eq!(report.recent_diagnostics[0].title, "first");
}
