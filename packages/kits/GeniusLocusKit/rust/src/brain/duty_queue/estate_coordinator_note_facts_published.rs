use crate::brain::calm_schedule::FACT_CHANGE_COUNTER_KEY;
use crate::coordinator::{EstateCoordinator, GeniusLocusKitError};
use crate::EstateHandle;

impl EstateCoordinator {
    pub fn note_facts_published(&self, handle: &EstateHandle) -> Result<(), GeniusLocusKitError> {
        let next = self.duty_fact_change_counter(handle)?.saturating_add(1);
        self.estate_for(handle)?.set_meta(FACT_CHANGE_COUNTER_KEY, &next.to_string()).map_err(|e|
            GeniusLocusKitError::UnderlyingEstateFailure { reason: format!("fact change counter: {e}") })
    }
}
