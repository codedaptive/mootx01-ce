use std::time::Duration;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MootAIChildLimits {
    /// Time with no request in flight before the child exits: its memory
    /// returns, and a model started GPU-first is tried on the Neural Engine
    /// again at the next start.
    pub(super) idle: Duration,
    /// Answers after which the child is recycled: once its requests in flight
    /// have answered it exits and the next request starts a fresh one. An
    /// engine need not return an unloaded model's memory to the process (Core
    /// AI's six load-run-unload cycles grew 129 MiB to 4,457 MiB), so a
    /// long-running child is replaced rather than trusted to shrink.
    pub(super) maximum_requests: u64,
}
