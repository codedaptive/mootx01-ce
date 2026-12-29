use std::collections::BTreeSet;
use crate::ModelPackageDescriptor;
use super::{died_unit, move_down, unit_of, Ending, MootAIModelChild, Outcome, Running, State};

impl MootAIModelChild {
    pub(super) fn child_ended(&self, st: &mut State, serial: u64, reason: &str, crash_signal: Option<i32>, ending: Ending) {
        if st.child.as_ref().map(|running| running.serial) != Some(serial) { return; }
        let running = st.child.take().expect("checked the serial above");
        let Running { process, process_id, requests, .. } = running;
        drop(requests);
        self.begin_stop(st, process, process_id, false);
        eprintln!("mootai child {serial} ended{}: {reason}",
            crash_signal.map(|signal| format!(" (signal {signal})")).unwrap_or_default());
        st.child_packages.clear();
        st.deaths_in_a_row += 1;
        st.last_death = Some((self.shared.setup.uptime)());
        let ended = std::mem::take(&mut st.in_flight);
        if crash_signal.is_some() {
            let held: BTreeSet<&String> = ended.values().filter_map(|entry| entry.package_id.as_ref()).collect();
            let reports: Vec<ModelPackageDescriptor> = held.into_iter()
                .filter_map(|package_id| st.packages.get(package_id).map(|load| load.descriptor.clone())).collect();
            st.reports.extend(reports);
        }
        let moved_down = (ending == Ending::Death && ended.values().any(|entry| entry.with_model))
            .then(|| self.move_model_down(st));
        for (id, entry) in ended {
            if entry.abandoned { continue; }
            let outcome = if ending == Ending::ProtocolFault { Outcome::ProtocolFault(reason.into()) }
                else { Outcome::Died(reason.into(), moved_down) };
            st.outcomes.insert(id, outcome);
        }
        self.shared.changed.notify_all();
    }

    fn move_model_down(&self, st: &mut State) -> bool {
        let model = &self.shared.model;
        let died_on = unit_of(st, model);
        let gpu_first = !st.gpu_first.is_empty();
        let Some(next) = move_down(died_on, st.start_unit, gpu_first) else { return false };
        eprintln!("mootai: {model}'s child died on {}; restarting it at {} (--start-unit)",
            died_unit(died_on, st.start_unit, gpu_first).as_str(), next.as_str());
        st.start_unit = Some(next);
        true
    }

    /// End the child on purpose (a restart, a recycle, an idle exit, nothing
    /// left to host): its stdin closes and it exits on the end of file, killed
    /// once `GRACEFUL_EXIT`, counted from this call, has passed with it still
    /// running. The kill phase then has its own deadline, a further
    /// `GRACEFUL_EXIT` counted from the end of its first look (the SIGKILL when
    /// one was sent; with no signal when the poll failed, or a fallback stop's
    /// first attempt on a busy handle), which bounds the wait before starts are
    /// refused, not the reap itself: background polling continues until exit is
    /// confirmed (`begin_stop`), without blocking the caller.
    /// The stop counts in `State.stops_pending` until the child is
    /// reaped, and `ready_child` starts no child while the count is above zero,
    /// so the stopping child is gone before any replacement starts.
    pub(super) fn stop_child(&self, st: &mut State) {
        let Some(running) = st.child.take() else { return };
        st.child_packages.clear();
        let Running { process, process_id, requests, .. } = running;
        drop(requests);
        self.begin_stop(st, process, process_id, true);
    }
}
