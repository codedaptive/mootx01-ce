use std::sync::{Arc, TryLockError};
use super::{resident_bytes_of, MootAIModelChild};

impl MootAIModelChild {
    /// One memory sample of the running child, taken without waiting on any
    /// lock. With an `owner`, only the first registered memory owner gets a
    /// value (`health` passes none and always asks for it). The sample is
    /// `None` if its state snapshot finds no child. A snapshot taken during a
    /// pending stop (a graceful stop, a kill's reap, or a reap past its
    /// deadline) finds `State.child` empty, and no replacement starts until the
    /// stop ends (S-191, S-196). A snapshot taken before the stop begins may
    /// still sample the stopping child's bytes (S-173).
    ///
    /// Both locks are tried, never waited on (S-173): the state is held across
    /// a launch's spawn and across a kill's signal, and the `Child` mutex across
    /// each of a stop's looks at the child, so a blocking sample would queue
    /// behind them, and a sampler on a timer would stall for as long as a spawn
    /// takes. A held lock reads as "no sample now"; the next sample asks again.
    pub(super) fn sampled_resident_bytes(&self, owner: Option<&str>) -> Option<i64> {
        // One state guard answers both questions (first owner, running
        // process), so the two cannot disagree about which child they saw.
        let st = match self.shared.state.try_lock() {
            Ok(st) => st,
            // A poisoned state is still the state: recover it as `lock` does.
            Err(TryLockError::Poisoned(poisoned)) => poisoned.into_inner(),
            Err(TryLockError::WouldBlock) => return None,
        };
        let is_owner = match owner {
            Some(owner) => st.memory_owners.first().is_some_and(|first| first == owner),
            None => true,
        };
        let process = st.child.as_ref().map(|running| Arc::clone(&running.process));
        // Dropped directly, not through `release`: a sampler delivers no death
        // reports (they stay in `st.reports` for the next lifecycle `release`,
        // which owns delivery), and `release` would take them here.
        drop(st);
        if !is_owner { return None; }
        let process = process?;
        let mut child = match process.try_lock() {
            Ok(child) => child,
            // Poison recovery as in `lock`: the `Child` handle is still usable.
            Err(TryLockError::Poisoned(poisoned)) => poisoned.into_inner(),
            Err(TryLockError::WouldBlock) => return None,
        };
        // `try_wait` before `id`: this handle reaps only under this mutex, so a
        // child it reaped is seen here, as is ECHILD from a reap elsewhere
        // (`.ok()?` reads it as no sample), and their pid, which the kernel may
        // have reused, is not read. A `waitpid` elsewhere in this process that
        // reaps the child after this poll is not excluded by the mutex, the same
        // window as `ReapPolicy::look` names.
        if child.try_wait().ok()?.is_some() { return None; }
        resident_bytes_of(child.id())
    }
}
