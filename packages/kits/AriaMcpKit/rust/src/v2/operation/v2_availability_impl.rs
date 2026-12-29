//! The visibility test of `V2Availability`.
use super::{V2Availability, V2AvailabilityInputs};

impl V2Availability {
    pub fn is_satisfied_by(&self, inputs: &V2AvailabilityInputs) -> bool {
        self.required_features.is_subset(&inputs.enabled_features)
            && self.required_lanes.is_subset(&inputs.visible_lanes)
            && self.required_capabilities.is_subset(&inputs.capabilities)
    }
}
