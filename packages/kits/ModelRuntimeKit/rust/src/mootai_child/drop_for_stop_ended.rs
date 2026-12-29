use std::sync::Arc;
use super::{FallbackStop, MootAIModelChild, StopEnded};

impl Drop for StopEnded {
    fn drop(&mut self) {
        let Some(shared) = self.shared.upgrade() else { return };
        let child = MootAIModelChild { shared };
        let mut st = child.lock();
        if self.reaped {
            st.stops_pending = st.stops_pending.saturating_sub(1);
            if st.overdue_stop.is_some_and(|overdue| overdue.process_id == self.process_id) { st.overdue_stop = None; }
        } else {
            // At most one stop is pending (one child at a time, and none starts
            // while the count is raised), so no other fallback stop is displaced.
            // Not polled here: this may run during an unwind, and the next call
            // through `lock`, `ready_child` or the idle watcher polls it.
            // `graceful_until: None` puts the fallback straight in its kill phase:
            // an unwind during the graceful wait (`exited_before`) discards the
            // rest of the graceful period, and the fallback's first poll is a
            // kill-phase look. No production panic source is known on that path.
            st.fallback_stop = Some(FallbackStop {
                process: Arc::clone(&self.process), process_id: self.process_id,
                policy: self.policy.clone(), graceful_until: None,
                signalled: self.signalled, reap_deadline: self.reap_deadline,
            });
        }
        child.shared.changed.notify_all();
        if std::thread::panicking() {
            // User callbacks can panic too: a second panic here would abort.
            // Keep reports queued for the next lifecycle release to deliver.
            drop(st);
        } else {
            child.release(st);
        }
    }
}
