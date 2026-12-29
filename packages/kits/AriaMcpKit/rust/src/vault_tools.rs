//! Vault tool surface — the `moot_vault_*` family backed by `vault-kit`.
//!
//! Export writes the vault and merges SHA-256 stamps into the export manifest
//! at `.moot/export-manifest.json`; status reads only the manifest; reconcile
//! re-hashes and diffs; import delegates to `VaultBridge`.
//! `moot_vault_job` polls a completed-job ledger (see below).
//! Each item lives in its own file under `vault_tools/`.
//!
//! ## SHA-256 export manifest
//!
//! The manifest's format and its disk I/O are VaultKit's codec
//! (`VaultExportManifest::read` and `VaultExportManifest::merge`); this module
//! decides what to stamp. After a successful `VaultBridge::export`,
//! `moot_vault_export` SHA-256 hashes ONLY the paths the export wrote (the
//! written-paths receipt `ExportReport::note_paths`, see
//! `vault_export_stamps`) and merges those stamps, with no drawer id, into the
//! manifest. Hashing only the export's written paths certifies exactly the
//! notes whose disk content agreed with the estate at export time; stamping
//! unwritten notes would certify agreement nobody verified.
//!
//! The merge replaces the stamped paths' entries. On a manifest that has a
//! `version` it keeps the entries other writers stamped and the keys it does
//! not know; a legacy manifest (no `version`) is not merged. A manifest newer than
//! `VaultExportManifest::SCHEMA_VERSION` is refused before export or a
//! reconcile apply writes anything (`vault_manifest_version_gate`).
//!
//! `.moot/` is hidden (leading `.`), so `ObsidianAdapter::to_ir` (which
//! skips hidden files) never reads the manifest as a note on re-import.
//!
//! SHA-256 is chosen for file-identity detection (did these bytes change?).
//! It is unrelated to the substrate's FNV-1a SimHash primitives, which answer
//! a semantic-similarity question.
//!
//! ## Reconcile two-step workflow
//!
//! `moot_vault_reconcile` is a two-step workflow:
//!   - Dry-run (default, `apply` absent or `false`): re-hashes the vault,
//!     diffs against the export manifest, and returns the candidate list.
//!     Writes nothing.
//!   - Apply mode (`apply=true`): refuses a manifest newer than this build
//!     can merge, then imports the import set by calling
//!     `VaultBridge::import_vault_reconciling` synchronously and merges the
//!     imported paths' stamps into the manifest. Idempotent per note's
//!     `stable_source_key` — a re-reconcile after a partial run is safe.
//!     Deleted files are always reported only; no drawer is expunged.
//!
//! ## moot_vault_job: synchronous-backend parity
//!
//! The wire keeps the `job_id` shape of `moot_vault_export` and
//! `moot_vault_import`, so the tool surface matches the wire contract. The
//! Rust backend is synchronous by design: `launch_export` and `launch_import`
//! block until completion before returning:
//!
//!   1. On completion, `launch_export` / `launch_import` assign a UUID job ID
//!      and record the completed `VaultJobRecord` in the in-process
//!      `VaultJobLedger`.
//!   2. `moot_vault_job(id)` is served from `VaultJobLedger::snapshot`. A
//!      known ID returns the completed record; an unknown ID returns the
//!      not-found shape of the wire contract.
//!   3. The ledger is bounded to the last 100 jobs (insertion order) to prevent
//!      unbounded memory growth in long-running server processes.
//!
//! This design is truthful: the caller is never told a job is "running" when
//! it has already finished synchronously. The `moot_vault_job` tool is present
//! with the wire schema and never returns `methodNotFound`.

mod column_type_from_label;
mod escape_vault_csv_field;
mod export_dataset_csvs;
mod export_job_result;
mod hash_all_notes;
mod import_dataset_notes;
mod import_job_result;
mod launch_export;
mod launch_import;
mod launch_import_error;
mod parse_vault_csv_cell;
mod parse_vault_csv_record;
mod scan_dataset_notes;
mod split_vault_csv_lines;
mod typed_value_to_csv_text;
mod vault_job_clock;
mod vault_job_entry;
mod vault_job_kind;
mod vault_job_launch;
mod vault_job_ledger;
mod vault_job_ledger_default;
mod vault_job_ledger_impl;
mod vault_job_record;
mod vault_job_result;
mod vault_job_snapshot;
mod vault_reconcile_candidate;
mod vault_reconcile_snapshot;
mod vault_reconcile_snapshot_struct;
mod vault_sensitivity_to_raw;
mod vault_status_snapshot;
mod vault_status_snapshot_struct;

pub use export_job_result::ExportJobResult;
pub use hash_all_notes::hash_all_notes;
pub use import_job_result::ImportJobResult;
pub use launch_export::launch_export;
pub use launch_import::launch_import;
pub use launch_import_error::LaunchImportError;
pub use vault_job_clock::VaultJobClock;
pub use vault_job_kind::VaultJobKind;
pub use vault_job_launch::VaultJobLaunch;
pub use vault_job_ledger::VaultJobLedger;
pub use vault_job_record::VaultJobRecord;
pub use vault_job_result::VaultJobResult;
pub use vault_job_snapshot::VaultJobSnapshot;
pub use vault_reconcile_candidate::VaultReconcileCandidate;
pub use vault_reconcile_snapshot::vault_reconcile_snapshot;
pub use vault_reconcile_snapshot_struct::VaultReconcileSnapshot;
pub use vault_status_snapshot::vault_status_snapshot;
pub use vault_status_snapshot_struct::VaultStatusSnapshot;
