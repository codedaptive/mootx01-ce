use std::collections::BTreeSet;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};
use crate::protocol::{WorkerRequest, WorkerResponse};
use crate::{RuntimeFailure, SLOTS_PER_CHIP};
use super::{unit_of, MootAIModelChild, MootAIFailure};

impl MootAIModelChild {
    pub(super) fn exchange(&self, model: Option<&str>, package_id: Option<&str>, timeout: Duration, answers_work: bool,
                build: &dyn Fn(u64) -> WorkerRequest, cancelled: &AtomicBool)
        -> Result<(WorkerResponse, u64), MootAIFailure> {
        self.served(model, package_id, Some(timeout), answers_work, build, cancelled)
    }

    pub(super) fn served(&self, model: Option<&str>, package_id: Option<&str>, timeout: Option<Duration>,
                answers_work: bool, build: &dyn Fn(u64) -> WorkerRequest, cancelled: &AtomicBool)
        -> Result<(WorkerResponse, u64), MootAIFailure> {
        let mut deaths = 0;
        let mut restarted_for: BTreeSet<String> = BTreeSet::new();
        loop {
            if cancelled.load(Ordering::Acquire) { return Err(MootAIFailure::Runtime(RuntimeFailure::Cancelled)); }
            let st = self.lock();
            let (mut st, ready) = self.ready_child(st, cancelled);
            if let Err(failure) = ready {
                self.release(st);
                return Err(failure);
            }
            if let Some(package_id) = package_id {
                if !st.child_packages.contains(package_id) {
                    let known = st.packages.contains_key(package_id);
                    self.release(st);
                    if !known { return Err(MootAIFailure::Runtime(RuntimeFailure::UnsupportedPackage)); }
                    self.ensure_loaded(package_id, cancelled)?;
                    continue;
                }
            }
            if let Some(unit) = model.and_then(|model| unit_of(&st, model)) {
                if st.free.get(&unit).copied().unwrap_or(SLOTS_PER_CHIP as i64) <= 0 && !st.in_flight.is_empty() {
                    st.waiting_for_slot += 1;
                    st = self.wait(st, Self::POLL);
                    st.waiting_for_slot -= 1;
                    self.release(st);
                    continue;
                }
            }
            let (id, serial, watchdog) = self.send(&mut st, build, model, package_id, answers_work, timeout);
            let (st, outcome) = self.await_outcome(st, id, serial, watchdog.map(|watchdog| Instant::now() + watchdog),
                cancelled);
            self.release(st);
            if let Some(result) = self.settled(outcome?, serial, model, &mut deaths, &mut restarted_for) { return result; }
        }
    }
}
