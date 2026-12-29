// brain/scheduler/api/signal_context.rs — the context handed to a signal's `emit` closure.

use super::{EstateHandleID, SignalID};

/// Context handed to a signal's `emit` closure. Times are nanoseconds
/// since the Unix epoch, kept as integers so the conformance gate
/// compares them exactly.
#[derive(Debug, Clone)]
pub struct SignalContext {
    pub signal_id: SignalID,
    pub handle: EstateHandleID,
    pub now_nanos: i64,
    pub last_run_at_nanos: Option<i64>,
}
