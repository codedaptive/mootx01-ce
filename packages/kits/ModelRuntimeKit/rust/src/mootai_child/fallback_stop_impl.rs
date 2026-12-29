use std::process::Child;
use std::sync::{Arc, Mutex};
use std::time::Instant;
use super::{FallbackStop, Polled, ReapPolicy};

impl FallbackStop {
    /// The stop of child `process_id` (`process`) under `policy`, graceful
    /// until `graceful_until` or, with `None`, killing at its first poll.
    pub(super) fn new(process: Arc<Mutex<Child>>, process_id: u32, policy: ReapPolicy, graceful_until: Option<Instant>) -> Self {
        Self { process, policy, graceful_until, reap_deadline: None, process_id, signalled: false }
    }

    /// Whether the graceful period is over (or there was none): the kill phase is due.
    pub(super) fn kill_phase_due(&self) -> bool {
        !matches!(self.graceful_until, Some(until) if Instant::now() < until)
    }

    /// Start the reap deadline, once, when the kill phase is due.
    pub(super) fn arm_reap_deadline(&mut self) {
        if self.reap_deadline.is_none() && self.kill_phase_due() {
            self.reap_deadline = Some(Instant::now() + self.policy.period);
        }
    }

    /// Whether a poll has confirmed this child's exit: a read exit status, or
    /// ECHILD (another process reaped it). A poll error other than ECHILD, a
    /// busy handle and a child still running leave the stop pending.
    pub(super) fn poll(&mut self) -> bool {
        // A local handle, so the guard does not keep `self` borrowed while the deadline is armed.
        let process = Arc::clone(&self.process);
        let mut child = match process.try_lock() {
            Ok(child) => child,
            Err(std::sync::TryLockError::Poisoned(error)) => error.into_inner(),
            Err(std::sync::TryLockError::WouldBlock) => {
                // No look can be taken, so neither the SIGKILL nor the exit can
                // be read now. The deadline still starts once the kill phase is
                // due, so a handle that stays busy cannot postpone the refusal of
                // starts for as long as it stays busy.
                self.arm_reap_deadline();
                return false;
            }
        };
        if self.reap_deadline.is_none() && self.graceful_until.is_some() {
            if matches!(self.policy.try_wait(&mut child, false), Polled::Exited) { return true; }
            if !self.kill_phase_due() { return false; }
        }
        let polled = self.policy.look(&mut child, &mut self.signalled);
        // After the first look: the SIGKILL has gone when the look read the
        // child running, and a failed look sent none.
        self.arm_reap_deadline();
        matches!(polled, Polled::Exited)
    }
}
