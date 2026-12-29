// The shared-content migration's surface on the coordinator.

use corpus_kit::EmbeddingModelConfig;
use genius_locus_kit::handle::EstateHandle;
use persistence_kit::Storage;
use persistence_kit_schema_migrations::SchemaUpgradeAdmission;
use std::sync::Arc;

use super::{
    SharedContentMigrationError, SharedContentMigrationReport, SharedContentMigrationState, SharedContentReclaimStatus,
};

pub trait SharedContentMigrationExt {
    fn set_shared_content_fault(&mut self, state: Option<SharedContentMigrationState>);
    fn shared_content_lane_must_stay_dark(
        storage: &Arc<dyn Storage>,
        admission: Option<&SchemaUpgradeAdmission>,
        wired_fingerprint: Option<&str>,
    ) -> Result<bool, SharedContentMigrationError>;
    fn shared_content_migration_state(
        &self,
        handle: &EstateHandle,
    ) -> Option<SharedContentMigrationState>;
    fn complete_shared_content_reclaim(
        &self,
        handle: &EstateHandle,
        admission: Option<&SchemaUpgradeAdmission>,
        now_millis: i64,
    ) -> Result<Option<persistence_kit::maintenance::MaintenanceReport>, SharedContentMigrationError>;
    fn shared_content_reclaim_status(&self, handle: &EstateHandle) -> SharedContentReclaimStatus;
    fn run_shared_content_migration(
        &mut self,
        handle: &EstateHandle,
        admission: Option<&SchemaUpgradeAdmission>,
        now_millis: i64,
        models: Vec<EmbeddingModelConfig>,
    ) -> Result<SharedContentMigrationReport, SharedContentMigrationError>;
    fn clear_parked_shared_content_migration(
        &self,
        handle: &EstateHandle,
        admission: Option<&SchemaUpgradeAdmission>,
        now_millis: i64,
    ) -> Result<(), SharedContentMigrationError>;
    /// Whether the migration is currently parked (circuit breaker tripped).
    fn shared_content_migration_is_parked(&self, handle: &EstateHandle) -> bool;
}
