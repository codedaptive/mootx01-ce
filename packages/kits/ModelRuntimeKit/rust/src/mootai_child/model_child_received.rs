use std::collections::BTreeMap;
use std::time::Instant;
use crate::protocol::{WorkerResponse, PROTOCOL_VERSION};
use crate::{ModelComputeUnit, ModelPlacements};
use super::{Ending, MootAIModelChild, Outcome};

impl MootAIModelChild {
    /// One frame from child `serial`.
    pub(super) fn received(&self, serial: u64, response: WorkerResponse) {
        let mut st = self.lock();
        if st.child.as_ref().map(|running| running.serial) != Some(serial) {
            self.release(st);
            return;
        }
        let fault = if response.protocol_version != PROTOCOL_VERSION {
            Some(format!("answered protocol {}", response.protocol_version))
        } else if let Some(refusal) = response.error.as_deref().filter(|error| error.starts_with(Self::VERSION_REFUSAL)) {
            Some(format!("refused protocol {PROTOCOL_VERSION}: {refusal}"))
        } else if !st.in_flight.contains_key(&response.request_id) {
            Some(format!("answered request {}, which is not in flight", response.request_id))
        } else {
            None
        };
        if let Some(reason) = fault {
            self.child_ended(&mut st, serial, &reason, None, Ending::ProtocolFault);
            self.release(st);
            return;
        }
        let entry = st.in_flight.remove(&response.request_id).expect("checked in flight above");
        for placement in response.placements.iter().flatten() {
            ModelPlacements::shared().record_for(placement.clone(), self.shared.requested_unit);
        }
        if let Some(slots) = response.slots {
            st.free = BTreeMap::from([(ModelComputeUnit::NeuralEngine, slots.neural_engine as i64),
                (ModelComputeUnit::Gpu, slots.gpu as i64), (ModelComputeUnit::Cpu, slots.cpu as i64)]);
        } else if let Some(unit) = entry.unit {
            *st.free.entry(unit).or_insert(0) += 1;
        }
        for status in response.load_state.iter().flatten() { st.states.insert(status.model.clone(), status.clone()); }
        if entry.answers_work && response.error.is_none() { st.deaths_in_a_row = 0; }
        let maximum = self.shared.setup.limits.maximum_requests();
        if let Some(running) = st.child.as_mut() {
            running.answers += 1;
            if running.answers >= maximum { st.restart_due = true; }
        }
        if !entry.abandoned { st.outcomes.insert(response.request_id, Outcome::Answered(response)); }
        if st.in_flight.is_empty() { st.idle_since = Some(Instant::now()); }
        self.shared.changed.notify_all();
        self.release(st);
    }
}
