use super::DutyKind;
use crate::coordinator::EstateCoordinator;
use crate::EstateHandle;

impl EstateCoordinator {
    pub(super) fn fact_extraction_lease_held_elsewhere(&self, handle: &EstateHandle) -> bool {
        self.fact_checkpoints(handle).is_ok_and(|checkpoints| {
            matches!(checkpoints.acquire_drain_lease(&DutyKind::FactExtraction.stream_id()), Ok(None))
        })
    }
}
