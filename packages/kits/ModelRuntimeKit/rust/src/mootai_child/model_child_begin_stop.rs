use std::process::Child;
use std::sync::{Arc, Mutex};
use std::time::Instant;
use super::{run_stop, spawn_stop, FallbackStop, MootAIModelChild, OverdueStop, ReapPolicy, State};

impl MootAIModelChild {
    /// Begin the stop of a child (pid `process_id`) already taken out of
    /// `State.child`, or one that never became `State.child` (a launch that
    /// failed after its spawn). With `graceful` the child first gets the
    /// graceful exit period, counted from this call, to exit by itself (its
    /// stdin is closed). Then, or at once when not `graceful` (a death, a
    /// watchdog, a protocol fault or a failed launch already decided to kill
    /// it), the kill phase begins: its first look polls the child and sends
    /// SIGKILL only if that poll read it still running, never after a poll error
    /// (`ReapPolicy::look`). The reap deadline, a further period, is counted
    /// from the end of that first look (after the SIGKILL when it was sent, and
    /// at the same point when it was not), and bounds how long starts wait
    /// before they are refused: an unreaped child past it is recorded in
    /// `State.overdue_stop`, and polling continues for as long as the child
    /// takes to exit. A poll that fails with ECHILD ends the stop at once
    /// (another process reaped the child); any other poll error leaves it
    /// pending (`Polled`).
    ///
    /// Two routes carry this out. Normally a stop thread of its own runs it
    /// (`run_stop`), and its `StopEnded` lowers the count and clears its overdue
    /// record once the exit is confirmed; a thread that unwinds first hands the
    /// child to the second route instead. If the OS refuses the thread, the stop
    /// is retained in `State.fallback_stop` and advanced by
    /// `poll_fallback_stop` from the idle watcher where one is running (not
    /// for a launch that failed before its watcher started), from `ready_child`'s
    /// loop and from every call that takes the state through `lock` (a memory
    /// sample only tries the lock, so it never advances a fallback stop; it
    /// polls only the running child, `State.child`, with `try_wait`, never a
    /// stopping one); a poll that confirms the
    /// exit lowers the count and clears the record. The count
    /// `State.stops_pending` is raised here for either route.
    ///
    /// Never waits on the child, so the caller may hold the state guard: the
    /// thread route waits off the lock, and the fallback route only polls
    /// (`try_lock` on the child, a nonblocking reap).
    pub(super) fn begin_stop(&self, st: &mut State, process: Arc<Mutex<Child>>, process_id: u32, graceful: bool) {
        let policy = ReapPolicy::of(st);
        // The graceful period starts here, at the stop request, on both routes.
        let graceful_until = graceful.then(|| Instant::now() + policy.period);
        // Raised before the thread exists, under the state guard the caller
        // holds, so no start can see the child gone and the count not yet up.
        st.stops_pending += 1;
        // A `Weak`, as `launch` and `watch_idle` hold: an `Arc` would keep
        // `Shared` alive for as long as the stop lasts and delay its drop's kill.
        let shared = Arc::downgrade(&self.shared);
        let (stopping, threaded_policy) = (Arc::clone(&process), policy.clone());
        // `run_stop` builds the stop's guard inside the thread: a closure
        // dropped unrun (the spawn failed) must not run the guard's lock under
        // the caller's state guard.
        let spawned = spawn_stop(st, move || run_stop(shared, stopping, process_id, graceful_until, threaded_policy));
        if spawned.is_err() {
            // No new OS resource is required for this fallback. A child that
            // became `State.child` already has an idle watcher, which stays
            // until this job ends.
            st.fallback_stop = Some(FallbackStop::new(process, process_id, policy, graceful_until));
            self.poll_fallback_stop(st);
        }
        self.shared.changed.notify_all();
    }

    /// Advance a threadless stop without blocking under the state guard. A poll
    /// that confirms the child's exit lowers the pending count and clears the
    /// stop's overdue record; otherwise the stop is recorded overdue once its
    /// reap deadline, armed by `FallbackStop::poll`, has passed.
    pub(super) fn poll_fallback_stop(&self, st: &mut State) {
        let Some(mut stop) = st.fallback_stop.take() else { return };
        if stop.poll() {
            st.stops_pending = st.stops_pending.saturating_sub(1);
            if st.overdue_stop.is_some_and(|overdue| overdue.process_id == stop.process_id) { st.overdue_stop = None; }
            self.shared.changed.notify_all();
        } else {
            if let Some(deadline) = stop.reap_deadline {
                if Instant::now() >= deadline && st.overdue_stop.is_none() {
                    st.overdue_stop = Some(OverdueStop { process_id: stop.process_id,
                        waited_seconds: stop.policy.period.as_secs_f64() });
                    self.shared.changed.notify_all();
                }
            }
            st.fallback_stop = Some(stop);
        }
    }
}
