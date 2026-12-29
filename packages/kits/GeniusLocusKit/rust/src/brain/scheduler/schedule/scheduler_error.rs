// brain/scheduler/schedule/scheduler_error.rs — the scheduler error
// vocabulary and its Display text.

use super::QueueOpenStep;
use crate::brain::scheduler::api::SignalID;

/// Scheduler-specific error cases. The wider error taxonomy (estate
/// lifecycle, manifest validation, fan-out) lives in `coordinator/`
/// and is unrelated to the standing-signals surface.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SchedulerError {
    /// `subscribe`, `unsubscribe`, or `request_fire` referenced a
    /// SignalID that is not currently registered.
    SignalNotRegistered(SignalID),
    /// The SQLite estate's durable signals queue could not be opened.
    QueueOpenFailed {
        /// The queue setup step that failed.
        step: QueueOpenStep,
        /// The source error rendered as a string.
        detail: String,
    },
    /// The HLC refused to mint a later stamp: its state is at the top of the
    /// range, so a signal emission could not be stamped and was not enqueued.
    CounterExhausted,
}

impl std::fmt::Display for SchedulerError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            SchedulerError::SignalNotRegistered(id) => write!(
                f,
                "signal {} is not registered with the addressed estate's scheduler",
                id.0
            ),
            SchedulerError::QueueOpenFailed { step, detail } => {
                write!(f, "signals queue open failed at {step:?}: {detail}")
            }
            SchedulerError::CounterExhausted => {
                write!(f, "HLC counter exhausted: the clock cannot mint a later stamp")
            }
        }
    }
}

impl std::error::Error for SchedulerError {}
