//! `EstateLifecycleCoordinator::create`: creates the estate when its database
//! is absent and writes the metadata sidecar.

use serde_json::Value;
use uuid::Uuid;

use super::estate_lifecycle_coordinator::EstateLifecycleCoordinator;
use super::estate_metadata::EstateMetadata;
use super::lifecycle_constants::{METADATA_FILE, SCHEMA_VERSION};
use super::state;
use super::write_json_atomically::write_json_atomically;
use crate::community::contract::mcp_envelope;

impl EstateLifecycleCoordinator {
    /// Creates the estate only when its database is absent; an existing file,
    /// even a damaged one, is refused with `action-refused` and left alone.
    pub fn create(&self, name: &str) -> Value {
        let _serial = self.serialise();
        if self.database_exists() {
            return mcp_envelope(state::blocked("action-refused"));
        }
        let estate_id = match self.opener.open_estate() {
            Ok(estate_id) => estate_id,
            // No estate UUID is known, so the summary carries a fresh one.
            Err(failure) => {
                let summary = state::summary(&Uuid::new_v4().to_string(), name, SCHEMA_VERSION);
                return mcp_envelope(state::corrupt(summary, failure));
            }
        };
        let metadata = EstateMetadata {
            name: name.to_string(),
            schema_version: SCHEMA_VERSION.to_string(),
            receipt_id: Uuid::new_v4().to_string(),
        };
        write_json_atomically(&self.layout_dir.join(METADATA_FILE), &metadata);
        let summary = state::summary(&estate_id.to_string(), name, SCHEMA_VERSION);
        mcp_envelope(state::ready(summary, &metadata.receipt_id))
    }
}
