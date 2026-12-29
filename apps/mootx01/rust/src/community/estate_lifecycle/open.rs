//! `EstateLifecycleCoordinator::open`: opens the estate named by its UUID.

use serde_json::Value;
use uuid::Uuid;

use super::estate_lifecycle_coordinator::EstateLifecycleCoordinator;
use super::state;
use crate::community::contract::mcp_envelope;

impl EstateLifecycleCoordinator {
    pub fn open(&self, estate_id: Uuid) -> Value {
        let _serial = self.serialise();
        if !self.database_exists() {
            return mcp_envelope(state::blocked("estate-missing"));
        }
        match self.opener.open_estate() {
            Ok(opened) if opened == estate_id => mcp_envelope(self.ready_from_metadata(opened)),
            Ok(_) => mcp_envelope(state::blocked("estate-missing")),
            Err(failure) => {
                let id = estate_id.to_string();
                mcp_envelope(self.refusal_state(failure, &id).unwrap_or_else(|| {
                    state::corrupt(state::summary_or_unknown(&id, self.read_metadata()), failure)
                }))
            }
        }
    }
}
