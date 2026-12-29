use std::sync::Arc;
use std::time::Duration;

use genius_locus_kit::{
    SchedulerConcurrencyPolicy as ConcurrencyPolicy, SchedulerDiagnosticReport as DiagnosticReport,
    SchedulerError, SchedulerNoopDispatcher, SchedulerResourceCostEstimate as ResourceCostEstimate,
    SchedulerSignalEmission as SignalEmission, SchedulerSignalSpec as SignalSpec,
    SchedulerSignalState as SignalState, SchedulerSignalTrigger as SignalTrigger, SerialLaneScheduler,
};
use substrate_types::hlc::HLCGenerator;

use crate::scheduler_parity::{inmem_signals_queue, t0};

#[test]
fn tick_refused_stamp_throws_counter_exhausted() {
    let cases: [(&str, i32, &[&str], bool); 2] = [
        ("exhausted", i32::MAX, &["refused"], false),
        ("one stamp left", i32::MAX - 1, &["stamped", "refused"], true),
    ];
    let mut failed = Vec::new();
    for (name, logical, titles, stamped) in cases {
        if std::panic::catch_unwind(|| {
            let (queue, _) = inmem_signals_queue();
            let mut scheduler = SerialLaneScheduler::new(
                "estate-parity-test".to_string(), SchedulerNoopDispatcher, queue, None,
                HLCGenerator::with_state(7, i64::MAX, logical),
            );
            let id = scheduler.register(
                SignalSpec {
                    name: "refused-stamp".into(),
                    trigger: SignalTrigger::Interval { seconds: Duration::from_secs(1) },
                    resource_cost: ResourceCostEstimate::ZERO,
                    freshness_target: Duration::from_secs(60),
                    concurrency_policy: ConcurrencyPolicy::Single,
                    emit: Arc::new(move |ctx| titles.iter().map(|title| {
                        SignalEmission::Diagnostic(DiagnosticReport {
                            title: (*title).into(),
                            detail: "diagnostic".into(),
                            observed_at_nanos: ctx.now_nanos,
                        })
                    }).collect()),
                },
                t0(),
            );
            let before = scheduler.report().into_iter().find(|r| r.signal_id == id).unwrap();
            assert_eq!(scheduler.tick(t0() + 5_000_000_000), Err(SchedulerError::CounterExhausted), "{name}: tick");
            let report = scheduler.report().into_iter().find(|r| r.signal_id == id).unwrap();
            let expected_history = if stamped { vec![(id, "diagnostic")] } else { vec![] };
            assert_eq!(scheduler.drain_history(), expected_history, "{name}: history");
            assert_eq!(report.emission_count, if stamped { 1 } else { 0 }, "{name}: emission count");
            if stamped {
                assert_eq!(report.recent_diagnostics[0].title, "stamped", "{name}: diagnostic");
            }
            assert_eq!(report.last_run_at_nanos, before.last_run_at_nanos, "{name}: last run");
            let expected_state = if stamped { SignalState::LastRan } else { before.state };
            assert_eq!(report.state, expected_state, "{name}: state");
        }).is_err() {
            failed.push(name);
        }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}
