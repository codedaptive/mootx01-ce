use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::MutexGuard;
use std::time::{Duration, Instant};
use crate::protocol::WorkerRequest;
use crate::{ModelComputeUnit, RuntimeFailure, SLOTS_PER_CHIP};
use super::{model_run_timeout, unit_of, Ending, InFlight, MootAIModelChild, MootAIFailure, Outcome, State};

impl MootAIModelChild {
    pub(super) fn send(&self, st: &mut State, build: &dyn Fn(u64) -> WorkerRequest, model: Option<&str>, package_id: Option<&str>,
            answers_work: bool, timeout: Option<Duration>) -> (u64, u64, Option<Duration>) {
        let id = self.shared.setup.next_request_id.fetch_add(1, Ordering::Relaxed);
        let unit = model.and_then(|model| unit_of(st, model));
        if let Some(unit) = unit { *st.free.entry(unit).or_insert(SLOTS_PER_CHIP as i64) -= 1; }
        let serial = st.child.as_ref().map_or(0, |running| running.serial);
        let request = build(id);
        let watchdog = watchdog(&request, unit, timeout);
        st.in_flight.insert(id, InFlight { package_id: package_id.map(String::from), unit, with_model: model.is_some(),
            answers_work, serial, abandoned: false, #[cfg(test)] watchdog });
        st.idle_since = None;
        if let Some(running) = &st.child {
            let _ = running.requests.send(request);
        }
        (id, serial, watchdog)
    }

    pub(super) fn await_outcome<'a>(&'a self, mut st: MutexGuard<'a, State>, id: u64, serial: u64,
                         deadline: Option<Instant>, cancelled: &AtomicBool)
        -> (MutexGuard<'a, State>, Result<Outcome, MootAIFailure>) {
        loop {
            if let Some(outcome) = st.outcomes.remove(&id) { return (st, Ok(outcome)); }
            if cancelled.load(Ordering::Acquire) {
                if let Some(entry) = st.in_flight.get_mut(&id) { entry.abandoned = true; }
                return (st, Err(MootAIFailure::Runtime(RuntimeFailure::Cancelled)));
            }
            let Some(deadline) = deadline else {
                st = self.wait(st, Self::POLL);
                continue;
            };
            let now = Instant::now();
            if now >= deadline {
                if st.in_flight.get(&id).is_some_and(|entry| entry.serial == serial) {
                    st.in_flight.remove(&id);
                    self.child_ended(&mut st, serial, &format!("request {id} outlived its watchdog"), None, Ending::Watchdog);
                }
                return (st, Err(MootAIFailure::TimedOut("mootai request deadline exceeded".into())));
            }
            st = self.wait(st, (deadline - now).min(Self::POLL));
        }
    }
}

fn watchdog(request: &WorkerRequest, unit: Option<ModelComputeUnit>, timeout: Option<Duration>) -> Option<Duration> {
    let predictions = request.encode.as_ref().map(|encode| encode.texts.len())
        .or_else(|| request.score.as_ref().map(|score| score.passages.len()));
    match predictions {
        Some(predictions) => unit.map(|_| model_run_timeout(predictions)),
        None => timeout,
    }
}
