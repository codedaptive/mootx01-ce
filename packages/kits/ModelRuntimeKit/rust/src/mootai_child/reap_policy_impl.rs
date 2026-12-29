use std::process::Child;
#[cfg(test)]
use std::sync::atomic::Ordering;
#[cfg(test)]
use std::sync::Arc;
use super::{MootAIModelChild, Polled, ReapPolicy, State};

impl ReapPolicy {
    /// The policy of a stop beginning now.
    pub(super) fn of(st: &State) -> Self {
        let period = MootAIModelChild::GRACEFUL_EXIT;
        #[cfg(test)]
        let period = st.graceful_exit.unwrap_or(period);
        #[cfg(not(test))]
        let _ = st;
        Self {
            period,
            #[cfg(test)]
            hold: st.reap_hold.clone(),
            #[cfg(test)]
            error: st.reap_error.clone(),
            #[cfg(test)]
            signals: Arc::clone(&st.signals_sent),
        }
    }

    /// Send the child SIGKILL. A send error is ignored: it neither proves
    /// exit nor releases the child, which stays owned until a poll reaps it.
    pub(super) fn signal(&self, child: &mut Child) {
        #[cfg(test)]
        self.signals.fetch_add(1, Ordering::AcqRel);
        let _ = child.kill();
    }

    /// A nonblocking OS reap poll, with per-child fault injection in tests.
    /// `kill_phase` says the graceful period is over: the test hold applies
    /// only then, so a graceful exit is always read from the OS.
    pub(super) fn try_wait(&self, process: &mut Child, kill_phase: bool) -> Polled {
        #[cfg(test)]
        if let Some(error) = self.error.as_ref().and_then(|error| error()) {
            return Polled::of(Err(std::io::Error::from_raw_os_error(error)));
        }
        if kill_phase && self.holds() { return Polled::Running; }
        Polled::of(process.try_wait())
    }

    /// One look at a child whose kill is due: a reap poll, then the SIGKILL
    /// only if that poll read the child still running and none was sent yet
    /// (`signalled` records it). The poll and the signal happen under one
    /// `Child` lock, so no reap through this handle falls between them. A
    /// `waitpid(-1)` elsewhere in the same parent process can still reap the
    /// child in that window, allowing pid reuse before `Child::kill`; std's
    /// `Child` has no pidfd path to bind the signal to this child's identity.
    ///
    /// No poll error is followed by a signal. A raw ECHILD error is classified
    /// `Polled::Exited` (`Polled::of`), not `Polled::Failed`: the child is gone,
    /// so there is nothing to signal. Any other error is `Polled::Failed`, which
    /// is not evidence of a running child, so it sends nothing either.
    /// `Child::kill` skips the syscall only for an exit status the handle has
    /// cached, and a failed poll caches none, so a signal after one would be
    /// sent to a pid that may by then belong to an unrelated process. The kill
    /// waits for a later poll that reads the child running.
    pub(super) fn look(&self, child: &mut Child, signalled: &mut bool) -> Polled {
        let polled = self.try_wait(child, true);
        if matches!(polled, Polled::Running) && !*signalled {
            self.signal(child);
            *signalled = true;
        }
        polled
    }

    /// Whether the test seam holds the reap: the child reads as still running.
    pub(super) fn holds(&self) -> bool {
        #[cfg(test)]
        { self.hold.as_ref().is_some_and(|hold| hold()) }
        #[cfg(not(test))]
        { false }
    }
}
