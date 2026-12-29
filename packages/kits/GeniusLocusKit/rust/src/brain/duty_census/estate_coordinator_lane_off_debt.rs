// brain/duty_census/estate_coordinator_lane_off_debt.rs — the span-encode
// debt held while its lane is off.

use crate::brain::duty_queue::DutyKind;
use crate::coordinator::{EstateCoordinator, GeniusLocusKitError};
use crate::EstateHandle;

impl EstateCoordinator {
    pub(super) fn lane_off_span_encode_debt(&self, handle: &EstateHandle, now_millis: i64) -> Result<usize, GeniusLocusKitError> {
        let kind = DutyKind::SpanEncode;
        let held = self.duty_census.borrow().get(handle).and_then(|census| census.counts.get(&kind).copied());
        let count = match held {
            Some(count) => count,
            None => {
                let Some(count) = self.count_duty_debt(handle, kind, now_millis)? else {
                    return Ok(self.duty_census_held(handle, kind));
                };
                self.duty_census.borrow_mut().entry(*handle).or_default().counts.insert(kind, count);
                count
            }
        };
        self.record_duty_reading(handle, kind, count, now_millis);
        Ok(count)
    }
}
