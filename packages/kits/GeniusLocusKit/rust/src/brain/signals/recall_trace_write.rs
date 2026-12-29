// brain/signals/recall_trace_write.rs
//
// GENIUSLOCUSKIT_SPEC "Reward traces leave the reply path": drives the
// background recall-trace writer on a 30 s cadence and surfaces each pass's
// report as a diagnostic.
//
// 30 s cadence, `.single` concurrency, diagnostic-only emission, injected
// closure for the live pass. Not in the default signal set: the host registers
// it with a closure over `EstateCoordinator::write_queued_recall_traces`.

use std::sync::Arc;
use std::time::Duration;

use crate::brain::scheduler::api::*;
use crate::coordinator::RecallTraceWriteReport;

pub struct RecallTraceWriteSignal;

impl RecallTraceWriteSignal {
    /// Cadence in seconds: 30 s, the first back-off wait of Calm scheduling,
    /// so a writer at base retries no sooner than a backed-off one would.
    pub const DEFAULT_CADENCE_SECONDS: u64 = 30;

    /// Stable name surfaced in `SignalReport.name`.
    pub const SIGNAL_NAME: &'static str = "recall-trace-write";

    /// Build a signal spec that runs one recall-trace writer pass on each fire.
    ///
    /// `write_cycle` returns the pass's report (`Ok`) or an error description
    /// (`Err`), surfaced as the "recall-trace-write.complete" or
    /// "recall-trace-write.error" diagnostic, so the scheduler's drain loop is
    /// not interrupted.
    pub fn spec<F>(write_cycle: Arc<F>) -> SignalSpec
    where
        F: Fn() -> Result<RecallTraceWriteReport, String> + Send + Sync + 'static,
    {
        SignalSpec {
            name: Self::SIGNAL_NAME.to_string(),
            trigger: SignalTrigger::Interval {
                seconds: Duration::from_secs(Self::DEFAULT_CADENCE_SECONDS),
            },
            resource_cost: ResourceCostEstimate::ZERO,
            freshness_target: Duration::from_secs(Self::DEFAULT_CADENCE_SECONDS * 2),
            concurrency_policy: ConcurrencyPolicy::Single,
            emit: Arc::new(move |context: &SignalContext| {
                let (title, detail) = match write_cycle() {
                    Ok(report) => (
                        "recall-trace-write.complete",
                        format!(
                            "wrote {} job(s), {} row(s); held {}; transactions {}; gave way {}; deferred {}; signal={}",
                            report.jobs_written, report.rows_written, report.jobs_held, report.transactions,
                            report.gave_way, report.deferred, context.signal_id.0
                        ),
                    ),
                    Err(msg) => ("recall-trace-write.error", format!("{}; signal={}", msg, context.signal_id.0)),
                };
                vec![SignalEmission::Diagnostic(DiagnosticReport {
                    title: title.into(),
                    detail,
                    observed_at_nanos: context.now_nanos,
                })]
            }),
        }
    }
}
