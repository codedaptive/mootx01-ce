//! The constructor of `V2AvailabilityInputs`.
use super::V2AvailabilityInputs;

impl V2AvailabilityInputs {
    pub fn new(build_id: impl Into<String>) -> Self {
        Self {
            build_id: build_id.into(),
            ..Self::default()
        }
    }
}
