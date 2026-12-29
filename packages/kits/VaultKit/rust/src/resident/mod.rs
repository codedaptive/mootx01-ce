//! The resident vault sync's types and pure cores.
//!
//! Past 150 lines only through its module list and its module and `cfg(test)` declarations.
//!
//! ## Module layout
//!
//! - `reconcile_report` — `ReconcileReport` (one cycle's outcome counts).
//! - `resident_conflict` — `ResidentConflict` (a conflict the estate won).
//! - `blocked_vault_deletion` — `BlockedVaultDeletion` (a vault deletion
//!   reported, not applied).
//! - `blocked_vault_import` — `BlockedVaultImport` (one entry on the
//!   operator's list of vault imports to look at).
//! - `blocked_vault_import_reason` — `BlockedVaultImportReason` (a screen
//!   rejection, or an import without a usable stamp).
//! - `is_vault_fenced` — the export privacy fence as a predicate.
//! - `vault_resident_error` — `VaultResidentError`;
//!   `vault_resident_error_require_poll_interval` — its refusal of a zero
//!   poll interval.
//! - `vault_resident_config` — `VaultResidentConfig` (the poll intervals).
//! - `resident_clock` — `ResidentClock` (the injected epoch-millisecond clock).
//! - `snapshot_delta` — `SnapshotDelta` (changed and deleted vault paths
//!   between two snapshots).
//! - `cycle_gate` — `CycleGate` (one cycle at a time, the rest FIFO).
//! - `cycle_admission` — `CycleAdmission` (a cycle's hold on the gate).
//! - `marked_survivors` — the inbound screen on a note's frontmatter marks.
//! - `inbound_lineage_ids` — the lineages an inbound note's import can write.
//! - `lineage_screen_survivors` — the inbound screen on the estate's
//!   restricted and secret lineages.
//! - `believed_drawer` — a lineage's believed row among a set of drawers.
//! - `live_lineage_rows` — a lineage's rows that are not tombstoned.
//! - `startup_classification` — `StartupClassification` (a startup note with
//!   no baseline: import or await export).
//! - `synced_note` — `SyncedNote` (a lineage's last agreed state).
//! - `resident_baselines` — `ResidentBaselines` (the agreed states and the
//!   stale-path texts).
//! - `failed_import` — `FailedImport` (an outstanding failed import's scope).
//! - `rejection_holds` — `RejectionHolds` (screen-rejected paths held against
//!   export).
//! - `conflict_decision` — `ConflictDecision` (skip, conflict, await export or
//!   import, for one screened note); `conflict_decision_at_restart` decides a
//!   startup note with no baseline through `RestartDecision`.
//! - `restart_decision` — `RestartDecision` (a startup note with no baseline,
//!   by its manifest stamp when usable, else by S-35's row rules).
//! - `resident_manifest_stamps` — `ResidentManifestStamps` (a cycle's
//!   export-manifest stamps, their pre-clear and the restart read).
//! - `manifest_failure` — `ManifestFailure` (which export-manifest read or
//!   merge failed); `manifest_failure_line` — the stderr line it logs.
//! - `resident_vault_files` — `ResidentVaultFiles` (the vault file access of
//!   the resident service and its watcher, the export manifest included).
//! - `vault_snapshot` — every `.md` file's modification time under a vault
//!   root.
//! - `disk_resident_vault_files` — `DiskResidentVaultFiles` (the vault files
//!   on disk, through `ObsidianAdapter`).
//! - `vault_watcher` — `VaultWatcher` (polls the vault's `.md` files and
//!   delivers changed and deleted paths).
//! - `vault_poll_interval` — `VAULT_POLL_INTERVAL` (the setting a zero vault
//!   poll interval is refused under).
//! - `vault_watch_state` — `VaultWatchState` (the state a watcher shares with
//!   its poll thread).
//! - `change_handler` — `ChangeHandler` (the handler a watcher delivers one
//!   poll's changed and deleted paths to).
//! - `shared_watch_state` — `SharedWatchState` (the watch state under its
//!   lock, with the condvar that wakes the poll loop on stop).
//! - `cycle_stage` — `CycleStage` (which cycle an admitted cycle body runs,
//!   for the service's test hook).
//! - `import_stage` — `ImportStage` (where an import cycle runs the service's
//!   import hook).
//! - `service_inner` — `ServiceInner` (what the service shares with its
//!   threads).
//! - `service_state` — `ServiceState` (the service's mutable state).
//! - `shared_state` — `SharedState` (the service state under one lock, and
//!   the estate-poll thread's wake signal); `estate_poll_wait` — one pass of
//!   its estate-poll wait.
//! - `poll_wait` — `PollWait` (one pass of an interval wait: stop, elapsed or
//!   wait); `next_poll_wait` — that pass decided without a clock, for the
//!   watcher's poll loop and the estate-poll thread.
//! - `service_inner_cycles` — the vault check and estate export cycles, and
//!   the estate push (drain, failed-import retry, write).
//! - `resident_import` — the import cycle (`import_vault_to_estate`).
//! - `resident_import_screen` — the import's inbound screen, the rejection
//!   holds it commits, and the survivors' reread.
//! - `resident_import_plan` — the import's per-note decision, into an
//!   `ImportPlan` (`import_plan`).
//! - `resident_import_apply` — the import's estate write and the baselines it
//!   establishes.
//! - `startup_mapped_lineages` — the startup preview of each note's lineage.
//! - `restart_inputs` — `RestartInputs` (the startup preview's lineages and
//!   the export manifest a startup note with no baseline is decided against).
//! - `resident_import_snapshot_adapter` — `ResidentImportSnapshotAdapter`
//!   (the screened notes as the import's vault adapter).
//! - `resident_export` — the estate write to the vault
//!   (`write_estate_to_vault`).
//! - `resident_export_recorder_adapter` — `ResidentExportRecorderAdapter`
//!   (the export's vault adapter, recording what it renders).
//! - `resident_export_record` — `ResidentExportRecord` (the notes one export
//!   rendered, their row ids, the paths it skipped, and whether its write
//!   returned).
//! - `resident_exported_note` — `ResidentExportedNote` (one rendered note).
//! - `resident_read_texts` — `ResidentReadTexts` (the text last read or
//!   written at each vault path, and the paths an export skipped because
//!   their file changed since).
//! - `startup_resync` — the startup resync (`startup_resync`).
//! - `startup_window_drain` — the startup resync's drain of vault changes
//!   made while its import ran (`drain_startup_window`).
//! - `vault_resident_service` — `VaultResidentService` (the resident vault
//!   sync: construction, `stop` and the record accessors).
//! - `vault_resident_service_start` — `VaultResidentService::start` and the
//!   estate-poll thread.
//! - `vault_resident_service_test_hooks` — the service's manual cycles, the
//!   state the tests read, and its cycle and import hooks (test builds and the
//!   `test-seams` feature).
//! - `memory_resident_vault_files` — `MemoryResidentVaultFiles` (an in-memory
//!   vault for the service's tests; test builds and the `test-seams` feature).

pub mod believed_drawer;
pub mod blocked_vault_deletion;
pub mod blocked_vault_import;
pub mod blocked_vault_import_reason;
mod change_handler;
pub mod conflict_decision;
mod conflict_decision_at_restart;
pub mod cycle_admission;
pub mod cycle_gate;
pub mod cycle_stage;
pub mod disk_resident_vault_files;
mod estate_poll_wait;
pub mod failed_import;
mod import_plan;
mod live_lineage_rows;
mod manifest_failure;
mod manifest_failure_line;
mod next_poll_wait;
mod poll_wait;
pub mod import_stage;
pub mod inbound_lineage_ids;
pub mod is_vault_fenced;
pub mod lineage_screen_survivors;
pub mod marked_survivors;
pub mod reconcile_report;
pub mod rejection_holds;
pub mod resident_baselines;
pub mod resident_clock;
pub mod resident_conflict;
mod resident_export;
mod resident_export_record;
mod resident_export_recorder_adapter;
mod resident_exported_note;
mod resident_import;
mod resident_import_apply;
mod resident_import_plan;
mod resident_import_screen;
mod resident_import_snapshot_adapter;
mod resident_manifest_stamps;
mod resident_read_texts;
pub mod resident_vault_files;
pub mod restart_decision;
mod restart_inputs;
mod service_inner;
mod service_inner_cycles;
mod service_state;
mod shared_state;
mod shared_watch_state;
pub mod snapshot_delta;
pub mod startup_classification;
mod startup_mapped_lineages;
mod startup_resync;
mod startup_window_drain;
pub mod synced_note;
pub mod vault_resident_config;
pub mod vault_resident_error;
mod vault_resident_error_require_poll_interval;
pub mod vault_resident_service;
mod vault_resident_service_start;
#[cfg(any(test, feature = "test-seams"))]
mod vault_resident_service_test_hooks;
mod vault_poll_interval;
pub mod vault_snapshot;
mod vault_watch_state;
pub mod vault_watcher;

#[cfg(any(test, feature = "test-seams"))]
pub(crate) mod memory_resident_vault_files;
#[cfg(test)]
mod believed_drawer_tests;
#[cfg(test)]
mod cycle_admission_tests;
#[cfg(test)]
mod startup_classification_tests;
#[cfg(test)]
mod resident_baselines_tests;
#[cfg(test)]
mod failed_import_tests;
#[cfg(test)]
mod rejection_holds_tests;
#[cfg(test)]
mod conflict_decision_tests;
#[cfg(test)]
mod reconcile_report_tests;
#[cfg(test)]
mod resident_conflict_tests;
#[cfg(test)]
mod blocked_vault_deletion_tests;
#[cfg(test)]
mod blocked_vault_import_tests;
#[cfg(test)]
mod is_vault_fenced_tests;
#[cfg(test)]
mod vault_resident_error_tests;
#[cfg(test)]
mod vault_resident_error_require_poll_interval_tests;
#[cfg(test)]
mod vault_watcher_start_tests;
#[cfg(test)]
mod vault_resident_config_tests;
#[cfg(test)]
mod snapshot_delta_tests;
#[cfg(test)]
mod estate_poll_wait_tests;
#[cfg(test)]
mod cycle_gate_tests;
#[cfg(test)]
mod marked_survivors_tests;
#[cfg(test)]
mod inbound_lineage_ids_tests;
#[cfg(test)]
mod lineage_screen_survivors_tests;
#[cfg(test)]
mod resident_import_snapshot_adapter_tests;
#[cfg(test)]
mod resident_export_record_tests;
#[cfg(test)]
mod resident_read_texts_tests;
#[cfg(test)]
mod resident_export_recorder_adapter_tests;
#[cfg(test)]
mod restart_decision_tests;
#[cfg(test)]
mod import_plan_tests;
#[cfg(test)]
mod resident_manifest_stamps_tests;
#[cfg(test)]
mod conflict_decision_at_restart_tests;
#[cfg(test)]
mod live_lineage_rows_tests;
#[cfg(test)]
mod manifest_failure_line_tests;
#[cfg(test)]
mod next_poll_wait_tests;
