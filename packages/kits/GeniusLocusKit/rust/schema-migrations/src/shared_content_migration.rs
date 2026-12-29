//! The resumable, fail-dark legacy migration (GLK shared-content 1.1).
//!
//! discovered → canonicalValidated → legacyInventoryCaptured →
//! legacyDerivedCleared → legacySchemaRetired → drawerIndexRebuilt →
//! verified → reclaimPending → complete
//!
//! Every transition is idempotent and persisted in a record INDEPENDENT of
//! the derived tables being replaced; a crash or cancellation resumes from
//! the last verified transition. The Corpus lane stays dark until
//! `verified`; LocusKit recall is available throughout. Protected state —
//! Drawers, relationships, unrelated/shared vectors — is never
//! reconstructed or deleted (baseline folds prove it at verification).
mod circuit_breaker_state;
mod clear_legacy_removed_sources;
mod detect_legacy_layout;
#[cfg(test)]
mod ladder_end_tests;
mod legacy_inventory;
mod protected_baseline;
mod rebuild_resume_index;
mod report_for;
mod retirement_declaration;
mod shared_content_migration_error;
mod display_for_shared_content_migration_error;
mod shared_content_migration_ext;
mod shared_content_migration_ext_for_coordinator;
mod shared_content_migration_record;
mod shared_content_migration_report;
mod shared_content_migration_state;
mod shared_content_migration_store;
mod shared_content_reclaim_status;
mod shared_content_training_capacity;
mod stamp_hop_target_if_below;
mod state_token;
mod storage_failure;
mod verify;

pub use circuit_breaker_state::CircuitBreakerState;
pub(crate) use detect_legacy_layout::detect_legacy_layout;
pub use shared_content_migration_error::SharedContentMigrationError;
pub use shared_content_migration_ext::SharedContentMigrationExt;
pub use shared_content_migration_record::SharedContentMigrationRecord;
pub use shared_content_migration_report::SharedContentMigrationReport;
pub use shared_content_migration_state::SharedContentMigrationState;
pub use shared_content_migration_store::SharedContentMigrationStore;
pub use shared_content_reclaim_status::SharedContentReclaimStatus;
pub use shared_content_training_capacity::SharedContentTrainingCapacity;

// The ladder test names the retirement declaration through this module.
#[cfg(test)]
use retirement_declaration::retirement_declaration;
