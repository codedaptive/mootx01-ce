// brain/signals/dreaming.rs
//
// Architecture spec §11.2 row 1 / cookbook §15 — the dreaming daemon.
// Each fire invokes a synchronous, no-argument cycle returning the count
// of proposals already persisted by the daemon's sink, or an error string.
// Only diagnostics are emitted: the scheduler must not persist proposals again.
//
// The caller constructs a `DreamingDaemon` (neuron_kit) and captures it with
// its seam inputs in the closure; the closure takes no `now` argument.
// genius_locus_kit cannot depend on neuron_kit (circular crate dependency).
// Without a daemon, `default_spec` reports that no cycle ran.

use std::sync::Arc;
use std::time::Duration;

use crate::brain::scheduler::api::*;

pub struct DreamingSignal;

impl DreamingSignal {
    /// Default cadence in seconds.
    pub const DEFAULT_CADENCE_SECONDS: u64 = 86_400;

    /// Stable name surfaced in `SignalReport.name`.
    pub const SIGNAL_NAME: &'static str = "dreaming-daemon";

    /// Build a signal spec that invokes the dreaming daemon on each fire.
    ///
    /// `daemon_cycle` returns the count of proposals already persisted by the
    /// daemon's sink, or an error string. Zero is correct when no proposals
    /// were needed. Each fire emits one completion or error diagnostic, never
    /// a proposal: the scheduler must not write the daemon's proposals again.
    ///
    /// The synchronous closure takes no arguments; the caller binds its seam
    /// inputs, including any clock input. The scheduler's `now_nanos` stamps
    /// the diagnostic only.
    pub fn spec<F>(daemon_cycle: Arc<F>) -> SignalSpec
    where
        F: Fn() -> Result<i64, String> + Send + Sync + 'static,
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
                let diagnostic = match daemon_cycle() {
                    Ok(count) => DiagnosticReport {
                        title: "dreaming-daemon.cycle.complete".into(),
                        detail: format!("proposals emitted this cycle: {count}"),
                        observed_at_nanos: context.now_nanos,
                    },
                    Err(error) => DiagnosticReport {
                        title: "dreaming-daemon.cycle.error".into(),
                        detail: error,
                        observed_at_nanos: context.now_nanos,
                    },
                };
                vec![SignalEmission::Diagnostic(diagnostic)]
            }),
        }
    }

    /// Build a diagnostic-only spec when no dreaming daemon is wired.
    ///
    /// Each fire reports that no cycle ran, rather than claiming a
    /// successful cycle with zero proposals. No daemon work is performed.
    pub fn default_spec() -> SignalSpec {
        SignalSpec {
            name: Self::SIGNAL_NAME.to_string(),
            trigger: SignalTrigger::Interval {
                seconds: Duration::from_secs(Self::DEFAULT_CADENCE_SECONDS),
            },
            resource_cost: ResourceCostEstimate::ZERO,
            freshness_target: Duration::from_secs(Self::DEFAULT_CADENCE_SECONDS * 2),
            concurrency_policy: ConcurrencyPolicy::Single,
            emit: Arc::new(|context: &SignalContext| {
                vec![SignalEmission::Diagnostic(DiagnosticReport {
                    title: "dreaming-daemon.not-wired".into(),
                    detail: "no dreaming daemon is wired to this signal; no cycle ran".into(),
                    observed_at_nanos: context.now_nanos,
                })]
            }),
        }
    }
}
