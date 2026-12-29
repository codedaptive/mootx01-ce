//! Typed ARIA v2 orchestration foundation.
//!
//! Catalog and surface registration live in `catalog.rs` and `surface.rs`, not
//! here.  This module's provider boundary carries the direct lower-engine values
//! for synthesis, migration, explicit promotion, and federated recall.  It never
//! calls a recipe runner or reparses a rendered response.

mod positive_limit;
mod tool_names;
mod v2_benchmark_report;
mod v2_compact_memory;
mod v2_confirm_migration_request;
mod v2_confirm_migration_request_impl;
mod v2_discard_outcome;
mod v2_discard_outcome_status;
mod v2_disqualified_migration;
mod v2_federated_search_data;
mod v2_federated_search_request;
mod v2_federated_search_request_impl;
mod v2_migration_confirmation_data;
mod v2_migration_confirmation_data_impl;
mod v2_migration_data;
mod v2_migration_entry;
mod v2_migration_entry_impl;
mod v2_migration_plan;
mod v2_migration_plan_impl;
mod v2_migration_ranking;
mod v2_orchestration_failure;
mod v2_orchestration_operation;
mod v2_orchestration_operation_impl;
mod v2_orchestration_provider;
mod v2_orchestration_service;
mod v2_orchestration_service_impl;
mod v2_run_migration_request;
mod v2_run_migration_request_impl;
mod v2_synthesis_data;
mod v2_synthesize_request;
mod v2_synthesize_request_impl;

pub use tool_names::{CONFIRM_MIGRATION_TOOL, FEDERATED_SEARCH_TOOL, RUN_MIGRATION_TOOL, SYNTHESIZE_TOOL};
pub use v2_benchmark_report::V2BenchmarkReport;
pub use v2_compact_memory::V2CompactMemory;
pub use v2_confirm_migration_request::V2ConfirmMigrationRequest;
pub use v2_discard_outcome::V2DiscardOutcome;
pub use v2_discard_outcome_status::V2DiscardOutcomeStatus;
pub use v2_disqualified_migration::V2DisqualifiedMigration;
pub use v2_federated_search_data::V2FederatedSearchData;
pub use v2_federated_search_request::V2FederatedSearchRequest;
pub use v2_migration_confirmation_data::V2MigrationConfirmationData;
pub use v2_migration_data::V2MigrationData;
pub use v2_migration_entry::V2MigrationEntry;
pub use v2_migration_plan::V2MigrationPlan;
pub use v2_migration_ranking::V2MigrationRanking;
pub use v2_orchestration_failure::V2OrchestrationFailure;
pub use v2_orchestration_operation::V2OrchestrationOperation;
pub use v2_orchestration_provider::V2OrchestrationProvider;
pub use v2_orchestration_service::V2OrchestrationService;
pub use v2_run_migration_request::V2RunMigrationRequest;
pub use v2_synthesis_data::V2SynthesisData;
pub use v2_synthesize_request::V2SynthesizeRequest;
