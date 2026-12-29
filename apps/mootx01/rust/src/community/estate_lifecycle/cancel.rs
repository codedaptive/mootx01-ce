//! `EstateLifecycleCoordinator::cancel`: marks the stored operation cancelled.

use serde_json::Value;
use uuid::Uuid;

use super::estate_lifecycle_coordinator::EstateLifecycleCoordinator;
use super::lifecycle_constants::OPERATION_STATE_FILE;
use super::operation_kind::OperationKind;
use super::state;
use super::write_json_atomically::write_json_atomically;
use crate::community::contract::mcp_envelope;

impl EstateLifecycleCoordinator {
    /// Marks the stored operation cancelled when its id matches. It stays
    /// resumable only if it was a resumable migration.
    pub fn cancel(&self, operation_id: Uuid) -> Value {
        let _serial = self.serialise();
        let Some(mut operation) = self
            .read_operation_state()
            .filter(|op| op.operation_id == operation_id.to_string())
        else {
            return mcp_envelope(state::blocked("operation-cancelled"));
        };
        let resumable = operation.resumable && operation.kind == OperationKind::Migrating;
        operation.kind = OperationKind::Cancelled;
        operation.resumable = resumable;
        write_json_atomically(&self.layout_dir.join(OPERATION_STATE_FILE), &operation);
        mcp_envelope(state::cancelled(resumable))
    }
}
