//! `EstateCoordinator::drain_recall_traces`: the readers' ungated drain of the `recall-trace`
//! stream.

use super::*;

impl EstateCoordinator {
    /// Write every queued recall trace before a reader of `recall_trace` reads,
    /// so the traces of every recall that replied before the read count
    /// (GENIUSLOCUSKIT_SPEC "Reward traces leave the reply path": queued
    /// traces count as written).
    ///
    /// Ungated: the reader may itself hold a foreground ticket (a
    /// `mark_recall_used` arriving through ARIA), so the drain never gives way.
    /// Failures are logged by the writer and the reader then reads what is
    /// written. `now_epoch_secs` is the reader's clock for drain telemetry.
    pub(crate) fn drain_recall_traces(&self, handle: &EstateHandle, now_epoch_secs: f64) -> RecallTraceWriteReport {
        self.write_recall_trace_jobs(handle, None, now_epoch_secs)
    }
}
