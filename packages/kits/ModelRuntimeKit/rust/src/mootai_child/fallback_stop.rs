use std::process::Child;
use std::sync::{Arc, Mutex};
use std::time::Instant;
use super::ReapPolicy;

/// A stop with no thread running it: retained when the OS cannot start its
/// dedicated thread, or when its thread unwound before confirming the exit
/// (`StopEnded`). All polls use try_lock and WNOHANG; neither a busy child
/// handle nor an uncertain OS result may block state access or release
/// ownership of the previous child, and a failed poll never leads to a SIGKILL
/// (`ReapPolicy::look`).
pub(super) struct FallbackStop {
    pub(super) process: Arc<Mutex<Child>>,
    pub(super) policy: ReapPolicy,
    /// The end of the graceful exit period, counted from the stop request;
    /// `None` for a stop that kills at once.
    pub(super) graceful_until: Option<Instant>,
    /// The end of the reap deadline, armed by the poll that follows the end of
    /// the graceful period. It starts at the kill phase's first look, which is
    /// the SIGKILL when that look read the child running, the same point when
    /// the poll failed, and the first attempt when the child's handle was busy
    /// and no look could be taken. Armed, it bounds the starts' wait whether or
    /// not a poll has yet allowed the SIGKILL.
    pub(super) reap_deadline: Option<Instant>,
    /// The pid of the child this stop ends, which keys its overdue record.
    pub(super) process_id: u32,
    /// Whether the SIGKILL has been sent: at most once, after a poll that read
    /// the child running. The teardown (`Shared`'s drop) reads it so it never
    /// sends a second one.
    pub(super) signalled: bool,
}
