//! Optional historical migration catalog for GeniusLocusKit.
//!
//! The default feature set is empty. Consumers select the oldest supported
//! estate-format floor; additive features compile only the contiguous capsules
//! from that floor to the current runtime.
//!
//! Geometry normalization is unconditional. It is a file-geometry concern, not
//! a schema concern, and runs on any plaintext estate with nonzero
//! reserved-bytes-per-page regardless of migration floor.
//!
//! Layout adoptions: one. `flat_layout` (`FlatLayoutMigration`) moves a
//! pre-catalog estate from the configuration directory into
//! `databases/default/`, behind the `migration-flat-layout-to-catalog` feature.
//!
//! Base-directory capsule: one. The layout inside the base does not move.
//! On Windows the base itself moves, from `%LOCALAPPDATA%\MOOTx01`
//! to `%LOCALAPPDATA%\com.mootx01.ce`. `windows_base_directory_adoption` moves
//! the old base's content into the new one before the catalog opens.


#[cfg(test)]
#[path = "../tests/scratch/mod.rs"]
mod test_scratch;

#[cfg(any(
    feature = "migration-v1-0-to-v1-1",
    feature = "migration-v1-5-to-v1-6",
    feature = "migration-v1-9-to-v1-10",
    feature = "migration-v1-17-to-v1-18",
))]
mod migrate_unrecorded_schema;
#[cfg(any(
    feature = "migration-v1-10-to-v1-11",
    feature = "migration-v1-11-to-v1-12",
    feature = "migration-v1-12-to-v1-13",
    feature = "migration-v1-14-to-v1-15",
))]
mod record_historical_composite;
mod require_schema_upgrade_admission;
pub(crate) use require_schema_upgrade_admission::require_schema_upgrade_admission;

pub mod manifest_preference_fold;
pub mod preference_table_migration;
pub use manifest_preference_fold::ManifestPreferenceFoldReport;
pub use preference_table_migration::{import_into, moved_values, PreferenceTableMigrationError, PreferenceTableMigrationReport};

mod mark_vacuum_pending;
mod vacuum_if_pending;
mod vacuum_pending_error;
pub use mark_vacuum_pending::mark_vacuum_pending;
pub use vacuum_if_pending::vacuum_if_pending;
pub use vacuum_pending_error::VacuumPendingError;

mod estate_manifest_refresh;
pub use estate_manifest_refresh::*;

mod windows_base_directory_adoption;
pub use windows_base_directory_adoption::*;

#[cfg(feature = "migration-flat-layout-to-catalog")]
mod flat_layout;
#[cfg(feature = "migration-flat-layout-to-catalog")]
pub use flat_layout::*;

mod geometry_normalization;
pub use geometry_normalization::*;

#[cfg(any(feature = "migration-v1-0-to-v1-1", feature = "migration-v1-6-to-v1-7"))]
#[path = "shared_content_migration/synapse_error_description.rs"]
mod synapse_error_description;

#[cfg(feature = "migration-v1-0-to-v1-1")]
mod shared_content_migration;

#[cfg(feature = "migration-v1-0-to-v1-1")]
pub use shared_content_migration::*;

#[cfg(feature = "migration-v1-4-to-v1-5")]
mod storage_ledger_kit_id_migration;

#[cfg(feature = "migration-v1-4-to-v1-5")]
pub use storage_ledger_kit_id_migration::*;

#[cfg(feature = "migration-v1-5-to-v1-6")]
mod index_composition_column_drop_migration;

#[cfg(feature = "migration-v1-5-to-v1-6")]
pub use index_composition_column_drop_migration::*;

#[cfg(feature = "migration-v1-6-to-v1-7")]
mod whole_record_float_vacuum_migration;

#[cfg(feature = "migration-v1-6-to-v1-7")]
pub use whole_record_float_vacuum_migration::*;

#[cfg(feature = "migration-v1-7-to-v1-8")]
mod fact_extraction_setting_migration;

#[cfg(feature = "migration-v1-7-to-v1-8")]
pub use fact_extraction_setting_migration::*;

#[cfg(feature = "migration-v1-8-to-v1-9")]
mod preference_seed_migration;

#[cfg(feature = "migration-v1-8-to-v1-9")]
pub use preference_seed_migration::*;

#[cfg(feature = "migration-v1-9-to-v1-10")]
mod matrix_record_migration;
#[cfg(feature = "migration-v1-9-to-v1-10")]
pub use matrix_record_migration::*;
#[cfg(feature = "migration-v1-10-to-v1-11")]
mod fact_derivation_migration;
#[cfg(feature = "migration-v1-11-to-v1-12")]
mod wing_lexicon_migration;
#[cfg(feature = "migration-v1-11-to-v1-12")]
pub use wing_lexicon_migration::*;
#[cfg(feature = "migration-v1-13-to-v1-14")]
mod derivation_coordination_migration;
#[cfg(feature = "migration-v1-13-to-v1-14")]
pub use derivation_coordination_migration::{migrate_derivation_coordination, DerivationCoordinationMigrationError};
#[cfg(feature = "migration-v1-14-to-v1-15")]
mod template_mask_migration;
#[cfg(feature = "migration-v1-14-to-v1-15")]
pub use template_mask_migration::{migrate_template_mask, TemplateMaskMigrationError};
#[cfg(feature = "migration-v1-15-to-v1-16")]
mod derivation_quality_rank_migration;
#[cfg(feature = "migration-v1-15-to-v1-16")]
pub use derivation_quality_rank_migration::{migrate_derivation_quality_rank, DerivationQualityRankMigrationError};
#[cfg(feature = "migration-v1-16-to-v1-17")]
mod grant_wire_form_migration;
#[cfg(feature = "migration-v1-16-to-v1-17")]
pub use grant_wire_form_migration::{converted_lifetime, converted_scope, migrate_grant_wire_form,
    GrantWireFormMigrationError, GrantWireFormMigrationReport};
#[cfg(feature = "migration-v1-17-to-v1-18")]
mod tombstone_shared_rows_migration;
#[cfg(feature = "migration-v1-17-to-v1-18")]
pub use tombstone_shared_rows_migration::{migrate_tombstone_shared_rows, TombstoneSharedRowsMigrationError,
    TombstoneSharedRowsMigrationReport};
#[cfg(feature = "migration-v1-18-to-v1-19")]
mod posture_declaration_stamp_migration;
#[cfg(feature = "migration-v1-18-to-v1-19")]
pub use posture_declaration_stamp_migration::{migrate_posture_declaration_stamp,
    PostureDeclarationStampMigrationError, PostureDeclarationStampMigrationReport};

pub mod derivation_quality_rank_backfill;
pub use derivation_quality_rank_backfill::{backfill_derivation_quality_ranks, DerivationQualityRankBackfillError,
    DerivationQualityRankBackfillReport};

pub mod derivation_outcome_spelling;
pub use derivation_outcome_spelling::{normalize_derivation_outcome_spellings, stored_outcome_spelling,
    DerivationOutcomeSpellingError, DerivationOutcomeSpellingReport, DERIVATION_OUTCOME_REWRITES};

pub mod template_fact_reprojection;
pub use template_fact_reprojection::{reproject_template_facts, TemplateFactReprojectionError, TemplateFactReprojectionReport};

pub mod canonical_payload_convergence;
pub use canonical_payload_convergence::{converge_canonical_payloads, CanonicalPayloadConvergenceError, CanonicalPayloadConvergenceReport};

pub mod typed_fact_identity_rederive;
mod has_current_result;
mod source_drawer;
pub use typed_fact_identity_rederive::{rederive_retired_typed_fact_results, retired_typed_target_policy_revision,
    TypedFactRederiveError, TypedFactRederiveReport};

pub mod recall_time_convergence;
pub use recall_time_convergence::{converge_recall_trace_times, RecallTimeConvergenceError, RecallTimeConvergenceReport};

#[cfg(feature = "migration-v1-12-to-v1-13")]
mod fact_canonical_value_migration;
#[cfg(feature = "migration-v1-12-to-v1-13")]
pub use fact_canonical_value_migration::*;
#[cfg(feature = "migration-v1-10-to-v1-11")]
pub use fact_derivation_migration::*;

mod upgrade_components;
mod upgrade_storage;
pub use upgrade_storage::upgrade_storage;
mod attach_sources;
mod admitted_estate;
pub use admitted_estate::AdmittedEstate;
mod admit_migration_chain;
mod admit_stamp;
mod chain_reaches_current;
mod compiled_floor;
mod compiled_hops;
mod estate_format_error_try_from;
#[cfg(test)]
mod estate_format_error_try_from_tests;
mod migration_chain_error;
mod migration_chain_ext;
mod migration_chain_ext_for_coordinator;
mod migration_chain_report;
mod run_compiled_chain;
mod stamp_admission;

pub use admit_migration_chain::admit_migration_chain;
pub use admit_stamp::admit_stamp;
pub use chain_reaches_current::chain_reaches_current;
pub use compiled_floor::compiled_floor;
pub use compiled_hops::compiled_hops;
pub use migration_chain_error::MigrationChainError;
pub use migration_chain_ext::MigrationChainExt;
pub use migration_chain_report::MigrationChainReport;
pub use stamp_admission::StampAdmission;
