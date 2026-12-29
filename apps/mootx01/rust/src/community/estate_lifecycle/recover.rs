//! `EstateLifecycleCoordinator::recover`: refused, since Community has no
//! authority escalation.

use serde_json::Value;

use super::estate_lifecycle_coordinator::EstateLifecycleCoordinator;
use super::state;
use crate::community::contract::mcp_envelope;

impl EstateLifecycleCoordinator {
    /// Refused for every choice with `authority-insufficient`: Community has
    /// no authority escalation.
    pub fn recover(&self, _choice_id: &str) -> Value {
        mcp_envelope(state::blocked("authority-insufficient"))
    }
}
