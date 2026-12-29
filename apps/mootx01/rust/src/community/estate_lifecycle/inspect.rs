//! `EstateLifecycleCoordinator::inspect`: the current estate state, read
//! without changing anything.

use serde_json::Value;

use super::estate_lifecycle_coordinator::EstateLifecycleCoordinator;
use super::operation_kind::OperationKind;
use super::state;
use crate::community::contract::mcp_envelope;

/// The corrupt state's estate id when the estate could not be read for its own.
const UNREADABLE_ESTATE_ID: &str = "00000000-0000-0000-0000-000000000000";

impl EstateLifecycleCoordinator {
    pub fn inspect(&self) -> Value {
        let _serial = self.serialise();
        if let Some(operation) = self.read_operation_state().filter(|op| op.kind == OperationKind::Migrating) {
            return mcp_envelope(state::migrating(&operation));
        }
        if !self.database_exists() {
            return mcp_envelope(state::needs_creation());
        }
        match self.opener.open_estate() {
            Ok(estate_id) => mcp_envelope(self.ready_from_metadata(estate_id)),
            Err(failure) => mcp_envelope(self.refusal_state(failure, UNREADABLE_ESTATE_ID).unwrap_or_else(|| {
                state::corrupt(state::summary_or_unknown(UNREADABLE_ESTATE_ID, self.read_metadata()), failure)
            })),
        }
    }
}
