//! The Community transfer endpoints: their result models, helpers,
//! coordinator, routes and listings. Rust twin of
//! apps/mootx01/Sources/MootCommunityDaemon/: its Transfer*, Export* and Job* model files,
//! CommunityTransferCoordinator.swift and the transfer routing of
//! CommunityContractDispatch.swift.
//!
//! The models serialize to the exact JSON shapes of the nine transfer
//! endpoints' results (fixtures/transfer.json); the outcome unions return the
//! MCP envelope. `CommunityTransferCoordinator` serves the nine endpoints
//! over a `CommunityTransferEstate`, one `impl` file per endpoint and job
//! body, and hands each submitted job to a `TransferJobRunner`
//! (`ThreadJobRunner` in the daemon). `transfer_dispatch` parses the nine
//! tools' arguments and routes them to the coordinator, and
//! `transfer_tool_specs` lists them. Jobs persist in `transfer-jobs.json` in the layout directory, in
//! Swift's Codable form, so either port reads the other's sidecar. The plan
//! helpers (plan token, estate fingerprint, file name, scope, format and
//! record classification) are `pub(super)` items, visible only inside
//! `transfer/`, except the format detection and the record classification:
//! `crate::test_support` re-exports those for the integration group, with the
//! job sidecar's `load_jobs`, `save_jobs` and `PersistedJob`, and
//! `transfer_dispatch`, and the coordinator's state lock and job start through
//! an accessor trait.
//!
//! No test file of its own: it holds only module declarations and re-exports.
//! The coordinator's tests are in tests/integration/community_transfer/; their
//! shared helpers and fakes are in `crate::test_support::community::transfer`.

mod cancellation_stage;
pub(crate) mod classification_result;
mod classify_import_bytes;
pub(crate) mod classify_import_file;
mod community_transfer_coordinator;
mod community_transfer_estate;
pub(crate) mod detect_format;
mod estate_fingerprint;
mod export_destination;
mod export_destination_outcome;
mod export_entry_exists;
mod export_execute;
mod export_failure;
mod export_failure_from_vault_kit_error;
mod export_failure_reason;
mod export_plan;
mod export_scope;
mod export_scopes;
mod export_scopes_result;
mod finish_job;
mod fresh_plan;
mod import_execute;
mod import_plan;
mod import_source;
mod is_real_export_directory;
mod job_cancel;
mod job_cancel_outcome;
mod job_sidecar;
mod job_status;
mod job_status_outcome;
pub(crate) mod load_jobs;
mod moot_json_root;
pub(crate) mod persisted_job;
mod plan_token;
mod queued_job;
mod resolve_scope;
mod run_export_job;
mod run_import_job;
pub(crate) mod save_jobs;
mod source_selection_outcome;
mod start_job;
mod submit_job;
mod thread_job_runner;
mod transfer_constants;
mod transfer_counts;
pub(crate) mod transfer_dispatch;
mod transfer_execution_outcome;
mod transfer_format;
mod transfer_job_runner;
mod transfer_job_state;
mod transfer_plan;
mod transfer_plan_outcome;
mod transfer_plan_record;
pub(crate) mod transfer_state;
mod transfer_tool_specs;
mod validate_file_name;

pub use cancellation_stage::CancellationStage;
pub use community_transfer_coordinator::CommunityTransferCoordinator;
pub use community_transfer_estate::CommunityTransferEstate;
pub use export_destination_outcome::ExportDestinationOutcome;
pub use export_failure::ExportFailure;
pub use export_scope::ExportScope;
pub use export_scopes_result::ExportScopesResult;
pub use job_cancel_outcome::JobCancelOutcome;
pub use job_status_outcome::JobStatusOutcome;
pub use source_selection_outcome::SourceSelectionOutcome;
pub use thread_job_runner::ThreadJobRunner;
pub use transfer_constants::{TRANSFER_JOBS_FILE, TRANSFER_TOOL_PREFIX};
pub use transfer_counts::TransferCounts;
pub use transfer_execution_outcome::TransferExecutionOutcome;
pub use transfer_format::TransferFormat;
pub use transfer_job_runner::TransferJobRunner;
pub use transfer_job_state::TransferJobState;
pub use transfer_plan::TransferPlan;
pub use transfer_plan_outcome::TransferPlanOutcome;
pub use transfer_tool_specs::transfer_tool_specs;
pub(crate) use transfer_dispatch::transfer_dispatch;
