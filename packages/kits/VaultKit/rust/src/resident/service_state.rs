//! `ServiceState`: the resident service's mutable state.

use std::sync::Arc;

use super::blocked_vault_deletion::BlockedVaultDeletion;
use super::blocked_vault_import::BlockedVaultImport;
use super::cycle_stage::CycleStage;
use super::failed_import::FailedImport;
use super::import_stage::ImportStage;
use super::rejection_holds::RejectionHolds;
use super::resident_baselines::ResidentBaselines;
use super::resident_conflict::ResidentConflict;
use super::resident_read_texts::ResidentReadTexts;

/// Called once per admitted cycle body, on the cycle's thread, before the body.
type CycleHook = Arc<dyn Fn(CycleStage) + Send + Sync>;

/// Called at each `ImportStage` of an import, on the cycle's thread.
type ImportHook = Arc<dyn Fn(ImportStage) + Send + Sync>;

/// The resident service's mutable state. Never held across a cycle body, a
/// hook, the clock or a coordinator call.
#[derive(Default)]
pub(super) struct ServiceState {
    pub(super) running: bool,
    /// The generation of the current `start`; a run whose token changed was
    /// superseded by a `stop` or a later `start`.
    pub(super) run_token: u64,
    generation: u64,
    pub(super) pending_conflicts: Vec<ResidentConflict>,
    pub(super) blocked_deletions: Vec<BlockedVaultDeletion>,
    pub(super) blocked_imports: Vec<BlockedVaultImport>,
    pub(super) baselines: ResidentBaselines,
    pub(super) holds: RejectionHolds,
    /// The text last read or written at each vault path, which an export
    /// rechecks each note's file against before replacing it.
    pub(super) read_texts: ResidentReadTexts,
    /// The outstanding failed import, which every estate push retries.
    pub(super) failed_import: Option<FailedImport>,
    pub(super) cycle_hook: Option<CycleHook>,
    pub(super) import_hook: Option<ImportHook>,
}

impl ServiceState {
    /// The next value of the service's generation counter.
    pub(super) fn next_generation(&mut self) -> u64 {
        self.generation = self.generation.wrapping_add(1);
        self.generation
    }
}
