use std::process::Child;
use std::sync::{Arc, Mutex, Weak};
use std::time::Instant;
use super::{exited_before, kill_and_reap, ReapPolicy, Shared, StopEnded};

/// The stop thread's work for the child `process` (pid `process_id`): the
/// graceful wait until `graceful_until` when there is one, then
/// `kill_and_reap`. It marks its guard reaped only once the exit is confirmed,
/// so a panic anywhere in between leaves the count raised and the child to a
/// fallback stop (`StopEnded`).
pub(super) fn run_stop(shared: Weak<Shared>, process: Arc<Mutex<Child>>, process_id: u32, graceful_until: Option<Instant>,
            policy: ReapPolicy) {
    let mut ended = StopEnded::new(shared.clone(), Arc::clone(&process), process_id, policy.clone());
    let exited = graceful_until.is_some_and(|until| exited_before(&process, &policy, until));
    if !exited { kill_and_reap(&process, process_id, &shared, &policy, &mut ended.signalled, &mut ended.reap_deadline); }
    // `exited_before` returned true on a confirmed exit, and `kill_and_reap`
    // returns only on one.
    ended.reaped = true;
}
