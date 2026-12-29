//! `EstateLifecycleCoordinator`: the estate opener, the layout directory and
//! the serial lock, and the steps the endpoints share (taking the lock,
//! checking for the database, reading the two sidecars, the ready state of an
//! opened estate). Each endpoint is its own `impl` file beside this one.

use std::path::PathBuf;
use std::sync::{Arc, Mutex, MutexGuard};

use serde_json::{Map, Value};
use uuid::Uuid;

use super::community_estate_opener::CommunityEstateOpener;
use super::estate_metadata::EstateMetadata;
use super::lifecycle_constants::{METADATA_FILE, OPERATION_STATE_FILE, SCHEMA_VERSION};
use super::persisted_operation_state::PersistedOperationState;
use super::read_json::read_json;
use super::state;

/// Serves the estate-lifecycle endpoints. Every call that reads or writes the
/// estate or a sidecar holds one lock, so those calls run one at a time, as
/// Swift's actor runs them; `migrate` and `recover` touch neither and take none.
pub struct EstateLifecycleCoordinator {
    pub(super) opener: Arc<dyn CommunityEstateOpener>,
    pub(super) layout_dir: PathBuf,
    serial: Mutex<()>,
}

impl EstateLifecycleCoordinator {
    /// `layout_dir` holds the two sidecars and must already exist.
    pub fn new(opener: Arc<dyn CommunityEstateOpener>, layout_dir: PathBuf) -> Self {
        Self { opener, layout_dir, serial: Mutex::new(()) }
    }

    pub(super) fn serialise(&self) -> MutexGuard<'_, ()> {
        self.serial.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    pub(super) fn database_exists(&self) -> bool {
        self.opener.database_path().exists()
    }

    /// Ready for an opened estate, named from the metadata sidecar or the
    /// Community defaults; a missing receipt id is minted fresh.
    pub(super) fn ready_from_metadata(&self, estate_id: Uuid) -> Map<String, Value> {
        let metadata = self.read_metadata();
        let name = metadata.as_ref().map_or("Community Estate", |m| m.name.as_str());
        let schema_version = metadata.as_ref().map_or(SCHEMA_VERSION, |m| m.schema_version.as_str());
        let receipt_id = metadata.as_ref().map_or_else(|| Uuid::new_v4().to_string(), |m| m.receipt_id.clone());
        state::ready(state::summary(&estate_id.to_string(), name, schema_version), &receipt_id)
    }

    pub(super) fn read_metadata(&self) -> Option<EstateMetadata> {
        read_json(&self.layout_dir.join(METADATA_FILE))
    }

    pub(super) fn read_operation_state(&self) -> Option<PersistedOperationState> {
        read_json(&self.layout_dir.join(OPERATION_STATE_FILE))
    }
}
