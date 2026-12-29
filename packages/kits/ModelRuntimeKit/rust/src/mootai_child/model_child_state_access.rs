use std::sync::MutexGuard;
use std::time::Duration;
use super::{MootAIModelChild, State};

impl MootAIModelChild {
    pub(super) fn lock(&self) -> MutexGuard<'_, State> {
        let mut st = self.shared.state.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
        self.poll_fallback_stop(&mut st);
        st
    }

    /// Unlock the state, then deliver the death reports it held, so a report
    /// can call back into this child.
    pub(super) fn release(&self, mut st: MutexGuard<'_, State>) {
        let reports = std::mem::take(&mut st.reports);
        drop(st);
        if let Some(report) = &self.shared.setup.on_child_death {
            for descriptor in &reports { report(descriptor); }
        }
    }

    pub(super) fn read<T>(&self, look: impl FnOnce(&State) -> T) -> T {
        let st = self.lock();
        let value = look(&st);
        self.release(st);
        value
    }

    pub(super) fn wait<'a>(&'a self, st: MutexGuard<'a, State>, at_most: Duration) -> MutexGuard<'a, State> {
        self.shared.changed.wait_timeout(st, at_most).unwrap_or_else(|poisoned| poisoned.into_inner()).0
    }
}
