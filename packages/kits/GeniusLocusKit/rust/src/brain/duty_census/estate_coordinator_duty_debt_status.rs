// brain/duty_census/estate_coordinator_duty_debt_status.rs — a duty's owed
// and payable debt, apart.

use super::DutyDebtStatus;
use crate::brain::duty_queue::DutyKind;
use crate::coordinator::{EstateCoordinator, GeniusLocusKitError};
use crate::EstateHandle;

impl EstateCoordinator {
    /// `kind`'s debt on `handle`, owed and payable apart, with why nothing is payable while its lane is off.
    pub fn duty_debt_status(&self, handle: &EstateHandle, kind: DutyKind, now_millis: i64)
        -> Result<DutyDebtStatus, GeniusLocusKitError> {
        let owed = self.duty_debt_at(handle, kind, now_millis)?;
        let stop_reason = match kind {
            DutyKind::SpanEncode => self.span_encode_lane_off_reason(handle),
            _ => None,
        };
        let payable = match kind {
            _ if stop_reason.is_some() => 0,
            DutyKind::WingLexicon => owed.saturating_sub(self.held_wing_refusals_owed(handle)),
            _ => owed,
        };
        Ok(DutyDebtStatus { owed, payable, stop_reason })
    }
}
