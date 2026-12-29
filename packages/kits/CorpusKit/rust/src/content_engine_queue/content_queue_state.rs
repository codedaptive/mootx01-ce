// content_queue_state.rs: `ContentQueueState`, the engine's mounted queue and its
// drain worker.

use super::*;

/// Engine-owned facade and worker lifecycle. Submission clocks outlive queue mounts.
pub(crate) struct ContentQueueState {
    pub(super) queue: Arc<ContentQueue>,
    pub(super) terminal_completions: Arc<ContentTerminalCompletions>,
    pub(super) stop: Arc<AtomicBool>,
    pub(super) worker: Option<JoinHandle<()>>,
    #[cfg(test)]
    pub(super) lease_trace: Arc<DrainLeaseTrace>,
}
