use super::SpanLaneDebt;
use crate::coordinator::{EstateCoordinator, GeniusLocusKitError};
use crate::EstateHandle;

impl EstateCoordinator {
    pub(crate) fn held_span_lane_debt(&self, handle: &EstateHandle) -> Result<SpanLaneDebt, GeniusLocusKitError> {
        if self.span_encode_lane_off_reason(handle).is_some() {
            if let Some(held) = self.duty_census.borrow().get(handle).and_then(|census| census.span_lane_debt) {
                return Ok(held);
            }
        }
        let estate = self.estate_for(handle)?;
        let debt = SpanLaneDebt {
            drawers: estate.count_span_index_debt().map_err(|e| GeniusLocusKitError::UnderlyingEstateFailure {
                reason: format!("count_span_index_debt: {e}"),
            })?,
            facts: estate.count_fact_vector_debt().map_err(|e| GeniusLocusKitError::UnderlyingEstateFailure {
                reason: format!("count_fact_vector_debt: {e}"),
            })?,
        };
        self.duty_census.borrow_mut().entry(*handle).or_default().span_lane_debt = Some(debt);
        Ok(debt)
    }
}
