use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::MutexGuard;
use crate::RuntimeFailure;
use super::{MootAIModelChild, MootAIFailure, State};

impl MootAIModelChild {
    /// A running child fit for the next request: a due restart waits for the
    /// requests in flight to answer, and a new child starts when none runs,
    /// once the previous child has been reaped (S-191: never two children
    /// resident).
    ///
    /// A start **waits** while the previous child's stop is pending and not
    /// overdue: through the graceful exit period (`GRACEFUL_EXIT`, counted from
    /// the stop request, absent for a stop that kills at once) and through the
    /// reap deadline (a further `GRACEFUL_EXIT`, counted from the end of the
    /// kill phase's first look: the SIGKILL when one was sent, the end of a look
    /// whose poll failed and sent none, or a fallback stop's first kill-phase
    /// attempt on a busy handle). That
    /// wait is bounded by those two periods, and ends early for a cancelled
    /// caller. A start **fails at once** once the reap deadline has
    /// expired with the child still unreaped (`State.overdue_stop`, S-196): it
    /// returns `PreviousChildNotExited` naming that child, waits for nothing and
    /// launches nothing, because the child is still resident and a second one
    /// would overlap it. The first start after the child's reap is confirmed,
    /// by its stop thread or by a fallback stop's poll, launches one.
    /// `UnavailableBackend` while the breaker is open; `Unavailable` when the
    /// child cannot start.
    pub(super) fn ready_child<'a>(&'a self, mut st: MutexGuard<'a, State>, cancelled: &AtomicBool)
        -> (MutexGuard<'a, State>, Result<(), MootAIFailure>) {
        loop {
            self.poll_fallback_stop(&mut st);
            if st.restart_due && st.child.is_some() {
                if st.in_flight.is_empty() {
                    self.stop_child(&mut st);
                    // The restart is this stop: a due flag left standing would
                    // stop whichever child a caller starts once it ends.
                    st.restart_due = false;
                    continue;
                }
                if cancelled.load(Ordering::Acquire) {
                    return (st, Err(MootAIFailure::Runtime(RuntimeFailure::Cancelled)));
                }
                st = self.wait(st, Self::POLL);
                continue;
            }
            // No child can be installed while a stop is pending, and the
            // wait re-runs the loop: another caller may have started the
            // child by the time the stop ends.
            if st.child.is_none() && st.stops_pending > 0 {
                // Past its reap deadline the stop's child is still resident
                // and may stay so indefinitely (uninterruptible sleep): refuse
                // rather than wait without a bound or start a second child.
                if let Some(overdue) = st.overdue_stop {
                    return (st, Err(MootAIFailure::PreviousChildNotExited {
                        process_id: overdue.process_id, waited_seconds: overdue.waited_seconds }));
                }
                if cancelled.load(Ordering::Acquire) {
                    return (st, Err(MootAIFailure::Runtime(RuntimeFailure::Cancelled)));
                }
                st.starts_waiting_for_stop += 1;
                st = self.wait(st, Self::POLL);
                st.starts_waiting_for_stop -= 1;
                continue;
            }
            st.restart_due = false;
            let launched = if st.child.is_none() { self.launch(&mut st) } else { Ok(()) };
            return (st, launched);
        }
    }
}
