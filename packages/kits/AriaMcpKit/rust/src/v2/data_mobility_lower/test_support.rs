//! Shared setup for the data-mobility lower tests.

use crate::estate_registry::EstateRegistry;
use crate::v2::data_mobility::V2DataMobilityAdmission;

pub(super) fn admission(registry: &EstateRegistry) -> V2DataMobilityAdmission {
    V2DataMobilityAdmission {
        estate_id: registry.default.estate_id,
        estate_handle: registry.default.handle,
        caller_binding: "test".to_owned(),
        authorization_generation: "test".to_owned(),
        now_millis: 0,
    }
}
