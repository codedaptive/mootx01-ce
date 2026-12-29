use crate::protocol::WorkerResponse;
use crate::ModelLoadStatus;
use super::{move_up, MootAIModelChild};

impl MootAIModelChild {
    pub(super) fn move_up_when_due(&self, response: &WorkerResponse, model: Option<&str>) {
        let Some(unit) = model.and_then(|model| response.load_state.iter().flatten().find(|status| status.model == model))
            .and_then(ModelLoadStatus::move_up_unit) else { return };
        let mut st = self.lock();
        if let Some(start_unit) = move_up(unit, self.shared.requested_unit, !st.gpu_first.is_empty()) {
            st.restart_due = true;
            st.start_unit = start_unit;
        }
        self.release(st);
    }
}
