// brain/duty_queue/estate_coordinator_duty_limits.rs — the coordinator's duty
// limits and the shared duty error.

use super::{DutyKind, DutyLimits};
use crate::coordinator::{EstateCoordinator, GeniusLocusKitError};
use crate::EstateHandle;

impl EstateCoordinator {
    /// Install the limits for `handle`. Absent, `DutyLimits::default()` applies.
    pub fn configure_duty_limits(&mut self, handle: &EstateHandle, limits: DutyLimits) {
        self.duty_limits.borrow_mut().insert(*handle, limits);
    }

    /// The limits in force for `handle`.
    pub fn duty_limits(&self, handle: &EstateHandle) -> DutyLimits {
        self.duty_limits.borrow().get(handle).copied().unwrap_or_default()
    }

    pub(super) fn duty_failure(kind: DutyKind, detail: String) -> GeniusLocusKitError {
        GeniusLocusKitError::UnderlyingEstateFailure {
            reason: format!("duty {}: {detail}", kind.wire_name()),
        }
    }
}
