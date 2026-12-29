// The integration group of genius-locus-kit-migrations: tests that run a real
// coordinator's duty over a migrated estate. Selected only by GROUP=integration.
#[cfg(feature = "migration-v1-7-to-v1-8")]
#[path = "../../../../rust/tests/integration/fact_extraction_off_support.rs"]
mod fact_extraction_off_support;
#[cfg(feature = "migration-v1-7-to-v1-8")]
mod migrated_estate_fact_extraction_tests;
#[cfg(feature = "migration-v1-10-to-v1-11")] mod corpus_attached_upgrade_tests;
mod maintenance_root_rebuild;
#[cfg(feature = "migration-v1-18-to-v1-19")]
mod convergence_upgrade_tests;
mod admit_over_storage;
#[path = "../scratch/mod.rs"]
mod scratch;
#[path = "../upgrade_queue.rs"]
mod upgrade_queue;
#[cfg(feature = "migration-v1-0-to-v1-1")]
mod upgrade_without_layout_row;
#[path = "../geometry_normalization/support.rs"]
mod geometry_support;
mod online_open_leaves_geometry_tests;
mod upgrade_not_admitted;
mod step_admission_refusal;
#[cfg(feature = "migration-flat-layout-to-catalog")]
mod flat_layout_migration_tests;
#[path = "../../../tests/estate_format_write_log.rs"]
mod estate_format_write_log;
#[cfg(all(feature = "migration-v1-16-to-v1-17", feature = "migration-v1-17-to-v1-18", feature = "migration-v1-18-to-v1-19"))]
mod upgrade_from_1_16;
#[cfg(feature = "migration-v1-0-to-v1-1")]
#[path = "../shared_content_migration_tests/legacy_estate.rs"]
mod legacy_estate;
#[cfg(feature = "migration-v1-0-to-v1-1")]
#[path = "../shared_content_migration_tests/legacy_layout.rs"]
mod legacy_layout;
#[cfg(feature = "migration-v1-0-to-v1-1")]
#[path = "../shared_content_migration_tests/support.rs"]
mod support;
#[cfg(feature = "migration-v1-0-to-v1-1")]
mod legacy_upgrade;
