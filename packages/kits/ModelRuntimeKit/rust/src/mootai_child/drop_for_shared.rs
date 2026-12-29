use super::{kill_now, ReapPolicy, Shared};

impl Drop for Shared {
    fn drop(&mut self) {
        let state = self.state.get_mut().unwrap_or_else(|poisoned| poisoned.into_inner());
        // Teardown: no later start is left to refuse, so there is no pending
        // count to keep and no refusal to record. The child is killed here
        // (`kill_now`, which signals only after a poll reads it running, and
        // after a failed poll signals nothing and drops the handle) and reaped
        // within the reap deadline, counted from the end of the first look; a
        // child still unreaped then is left to a detached reaper thread,
        // so a stuck child cannot hold the thread that drops the last clone. A
        // retained fallback stop passes whether it already sent its SIGKILL, so
        // the teardown never sends a second one.
        let policy = ReapPolicy::of(state);
        if let Some(running) = state.child.take() { kill_now(&running.process, &policy, false); }
        if let Some(stop) = state.fallback_stop.take() { kill_now(&stop.process, &stop.policy, stop.signalled); }
    }
}
