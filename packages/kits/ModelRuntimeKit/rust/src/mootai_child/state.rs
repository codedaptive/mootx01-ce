use std::collections::{BTreeMap, BTreeSet, HashMap};
#[cfg(test)]
use std::sync::Arc;
#[cfg(test)]
use std::time::Duration;
use std::time::Instant;
use crate::protocol::ClassifierLoad;
use crate::{ModelComputeUnit, ModelLoadStatus, ModelPackageDescriptor};
use super::{FallbackStop, InFlight, MootAIHosting, Outcome, OverdueStop, Running};

#[derive(Default)]
pub(super) struct State {
    pub(super) hosting: MootAIHosting,
    pub(super) gpu_first: BTreeSet<String>,
    pub(super) start_unit: Option<ModelComputeUnit>,
    pub(super) child: Option<Running>,
    pub(super) launches: u64,
    pub(super) in_flight: HashMap<u64, InFlight>,
    /// How requests in flight ended, for their callers to collect.
    pub(super) outcomes: HashMap<u64, Outcome>,
    /// Free slots per chip from the latest answer, less the sends since; empty before the first answer.
    pub(super) free: BTreeMap<ModelComputeUnit, i64>,
    /// Every model's load state from the latest answers.
    pub(super) states: BTreeMap<String, ModelLoadStatus>,
    /// The child must be replaced once its requests in flight have answered.
    pub(super) restart_due: bool,
    /// Every package loaded through this child, with what its load sends.
    pub(super) packages: BTreeMap<String, ClassifierLoad>,
    /// The packages loaded in the current child, and those being loaded.
    pub(super) child_packages: BTreeSet<String>,
    pub(super) loading_packages: BTreeSet<String>,
    /// Who reports the child's memory, in registration order: only the first,
    /// so the runtime manager's sum over backends counts the one process once.
    pub(super) memory_owners: Vec<String>,
    /// How many ended children are not yet reaped: each raised by `begin_stop`
    /// (a graceful stop, the kill of a child that died, hit its watchdog or
    /// faulted the protocol, or the kill of a child whose launch failed after
    /// its spawn) before its stop thread or fallback stop runs, and lowered only
    /// when the child's exit is confirmed: by a stop thread's `StopEnded` after
    /// its reap, or by the `poll_fallback_stop` call whose poll confirms it. A
    /// confirmed exit is a read exit status, or ECHILD on that child (another
    /// process reaped it). A stop thread that unwinds without a confirmed exit
    /// does not lower the count: `StopEnded` hands its child to a fallback stop,
    /// which lowers it with its own confirmed exit. A child leaves
    /// `child` the moment it is ended, and `ready_child`
    /// installs no child while this is above zero (S-191), so there are never
    /// two children resident and a memory sample (S-173) reads `child` alone:
    /// it is `Some` only when the count is zero, and a pending stop reads none.
    /// The count stays raised for as long as the killed child stays unreaped,
    /// past the reap deadline too (S-196): the child is still resident, and the
    /// count does not pretend otherwise. Only one child exists at a time, so at
    /// most one stop is pending; it is a count and not a flag so that a stop's
    /// end lowers exactly its own raise and never clears another's, should a
    /// path ever end a child without going through `ready_child`'s wait.
    pub(super) stops_pending: usize,
    /// A stop with no thread running it: one whose dedicated thread could not
    /// start, or whose thread unwound before confirming the reap (`StopEnded`).
    /// The idle watcher, when one is running, `ready_child` and every `lock`
    /// call advance it with nonblocking polls only (`poll_fallback_stop`).
    pub(super) fallback_stop: Option<FallbackStop>,
    /// The pending stop whose child is still unreaped past its reap deadline
    /// (S-196): set by that stop's thread or fallback when the deadline expires,
    /// cleared by the matching stop's guard after its confirmed reap, or by its
    /// fallback's confirmed reap.
    /// While it is set `ready_child` refuses a
    /// start at once with `PreviousChildNotExited` and waits for nothing.
    pub(super) overdue_stop: Option<OverdueStop>,
    pub(super) deaths_in_a_row: u32,
    pub(super) last_death: Option<f64>,
    /// When the child last had nothing in flight; `None` while a request is.
    pub(super) idle_since: Option<Instant>,
    /// Callers waiting for a free slot (diagnostics and tests).
    pub(super) waiting_for_slot: usize,
    /// Starts waiting for a pending stop's child to be reaped (diagnostics and tests).
    pub(super) starts_waiting_for_stop: usize,
    /// Test seam: the one length that is both the graceful exit period (counted
    /// from the stop request) and the reap deadline (counted from the kill),
    /// which S-196 sets equal; `None` is `GRACEFUL_EXIT`. `begin_stop` snapshots
    /// it into the stop's `ReapPolicy`, so it applies to stops that begin after
    /// it is set. It exists only because the production period is five seconds.
    #[cfg(test)]
    pub(super) graceful_exit: Option<Duration>,
    /// Test seam: while it returns true every poll of a stop's kill phase (the
    /// first look, whose poll precedes the SIGKILL, and each after it) reads
    /// "still running" without asking the OS, so a reap can be held past its
    /// deadline. Its first call is the first look, immediately before the SIGKILL,
    /// so a gate can stamp the kill there.
    /// It exists only because no real child survives SIGKILL long enough to
    /// reach an expired reap deadline. `begin_stop` snapshots it into the
    /// stop's `ReapPolicy`.
    #[cfg(test)]
    pub(super) reap_hold: Option<Arc<dyn Fn() -> bool + Send + Sync>>,
    /// Test seam: refuse only the lifecycle stop thread, after launch succeeded.
    #[cfg(test)]
    pub(super) fail_stop_spawn: bool,
    /// Test seam: while it returns an errno, every poll of a stop (before the
    /// SIGKILL and after it) fails with that error without asking the OS.
    #[cfg(test)]
    pub(super) reap_error: Option<Arc<dyn Fn() -> Option<i32> + Send + Sync>>,
    /// Test seam: how many SIGKILLs the lifecycle has sent (`ReapPolicy::signal`),
    /// so a gate can prove that no signal followed an uncertain poll.
    #[cfg(test)]
    pub(super) signals_sent: Arc<std::sync::atomic::AtomicUsize>,
    /// Test seam: while set, a launch fails right after its spawn, as if the
    /// pipe setup had failed, and stores the spawned child's pid in the cell, so
    /// a gate can drive the path that ends a child which never became `child`.
    #[cfg(test)]
    pub(super) launch_fault: Option<Arc<std::sync::atomic::AtomicU32>>,
    /// Packages to report to `on_child_death`, delivered once the state is unlocked.
    pub(super) reports: Vec<ModelPackageDescriptor>,
}
