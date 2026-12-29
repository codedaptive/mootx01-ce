use super::{DutyClaim, DutyDrainReport, DutyKind};
use crate::coordinator::{EstateCoordinator, GeniusLocusKitError};
use crate::EstateHandle;

impl EstateCoordinator {
    pub fn drain_duty(&mut self, handle: &EstateHandle, kind: DutyKind, now_millis: i64) -> Result<DutyDrainReport, GeniusLocusKitError> {
        match self.claim_duty(handle, kind, now_millis)? {
            DutyClaim::Settled(report) => Ok(report),
            DutyClaim::Work(work) => {
                let output = work.run(&self.foreground_gate.clone());
                self.commit_duty(handle, output, now_millis)
            }
        }
    }
}
