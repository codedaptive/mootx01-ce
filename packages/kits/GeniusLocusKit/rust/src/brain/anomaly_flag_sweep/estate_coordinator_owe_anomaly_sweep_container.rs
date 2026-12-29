use super::AnomalyContainer;
use crate::{coordinator::EstateCoordinator, handle::EstateHandle};

impl EstateCoordinator {
    pub(crate) fn owe_anomaly_sweep_container(&self, handle: &EstateHandle, container: &AnomalyContainer) {
        self.anomaly_sweep_owed.borrow_mut().entry(*handle).or_default().insert(container);
    }
}
