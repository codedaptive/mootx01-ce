//! `EstateLifecycleCoordinator::migrate`: refused, since Community builds
//! have no migration source.

use serde_json::Value;
use uuid::Uuid;

use super::estate_lifecycle_coordinator::EstateLifecycleCoordinator;
use super::state;
use crate::community::contract::mcp_envelope;

impl EstateLifecycleCoordinator {
    /// Refused with `migration-interrupted`: no migration source exists for
    /// Community builds, and nothing is persisted, so inspect never reports a
    /// phantom migration.
    pub fn migrate(&self, _plan_id: Uuid) -> Value {
        mcp_envelope(state::blocked("migration-interrupted"))
    }
}
