use serde_json::{Map, Value};
use uuid::Uuid;

use super::estate_lifecycle_coordinator::EstateLifecycleCoordinator;
use super::estate_open_failure::EstateOpenFailure;
use super::state;

impl EstateLifecycleCoordinator {
    pub(super) fn refusal_state(&self, failure: EstateOpenFailure, estate_id: &str) -> Option<Map<String, Value>> {
        match failure {
            EstateOpenFailure::UpgradeRequired { found } => {
                let name = self.read_metadata().map_or_else(|| "Unknown".to_string(), |metadata| metadata.name);
                Some(state::migration_required(&Uuid::new_v4().to_string(), estate_id, &name, found))
            }
            EstateOpenFailure::FormatUnsupported => Some(state::blocked("format-unsupported")),
            _ => None,
        }
    }
}
