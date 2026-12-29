use super::duty_guard::duty_guard;
use super::{EstateDutyState, EstateHostStatus};

impl EstateHostStatus {
    /// The UUID of the estate the host serves.
    pub fn estate_id(&self) -> uuid::Uuid {
        self.estate_id
    }

    /// The host's duty state at the moment of the call.
    pub fn duty_state(&self) -> EstateDutyState {
        *duty_guard(&self.duty)
    }
}
