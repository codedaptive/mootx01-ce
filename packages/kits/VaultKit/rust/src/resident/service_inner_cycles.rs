//! `ServiceInner`'s cycle entry points: the vault check and the estate export,
//! each a complete cycle admitted through the service's gate, and the estate
//! push both the export cycle and the startup resync run.

use super::blocked_vault_deletion::BlockedVaultDeletion;
use super::cycle_stage::CycleStage;
use super::reconcile_report::ReconcileReport;
use super::service_inner::ServiceInner;

impl ServiceInner {
    /// Run one vault poll and apply its delta as a complete cycle. The zero
    /// report when stopped, when the gate closes before admission, or when the
    /// vault is unchanged.
    pub(super) fn check_vault_now(&self) -> ReconcileReport {
        let Some(_admission) = self.gate.acquire() else { return ReconcileReport::default() };
        if !self.is_running() {
            return ReconcileReport::default();
        }
        self.run_hook(CycleStage::VaultCheck);
        self.poll_vault()
    }

    /// Run one estate push (`export_estate_to_vault`) as a complete cycle.
    /// The zero report when stopped or when the gate closes before admission.
    pub(super) fn export_estate_now(&self) -> ReconcileReport {
        let Some(_admission) = self.gate.acquire() else { return ReconcileReport::default() };
        if !self.is_running() {
            return ReconcileReport::default();
        }
        self.run_hook(CycleStage::EstateExport);
        self.export_estate_to_vault()
    }

    /// Drain the vault delta, retry any failed import with its scope (the
    /// whole vault when it has none), then write the estate to the vault only
    /// if no import failure still stands (K-247). A retried startup failure
    /// keeps its startup row classification. Runs inside the caller's admitted
    /// cycle. Returns the notes exported plus the drain's and the retry's
    /// conflicts and the drain's blocked deletions; the drain's imports are
    /// not counted.
    pub(super) fn export_estate_to_vault(&self) -> ReconcileReport {
        let inbound = self.poll_vault();
        let failed_scope = self.shared.lock().failed_import.as_ref().map(|failure| failure.paths.clone());
        let retried = match failed_scope {
            Some(paths) => self.import_vault_to_estate(paths.map(|paths| paths.into_iter().collect()), false),
            None => ReconcileReport::default(),
        };
        let deferred = self.shared.lock().failed_import.is_some();
        let sync_count = if deferred { 0 } else { self.write_estate_to_vault((self.now)()).sync_count };
        ReconcileReport {
            sync_count,
            conflicts_resolved: inbound.conflicts_resolved + retried.conflicts_resolved,
            vault_deletions_blocked: inbound.vault_deletions_blocked,
        }
    }

    /// Poll the watcher inside the caller's admitted cycle: deletions are
    /// reported as blocked, never applied to the estate; changed notes are
    /// imported, together with any outstanding failed scope. The zero report
    /// while the watcher is stopped or the vault is unchanged.
    fn poll_vault(&self) -> ReconcileReport {
        let Some(delta) = self.watcher.poll() else { return ReconcileReport::default() };
        self.block_deletions(&delta.deleted);
        let vault_deletions_blocked = delta.deleted.len();
        let imported = if delta.changed.is_empty() {
            ReconcileReport::default()
        } else {
            self.import_vault_to_estate(Some(delta.changed), false)
        };
        ReconcileReport { vault_deletions_blocked, ..imported }
    }

    /// Record each deleted path as a blocked deletion at one detection instant,
    /// and drop its stale-path text, read text and rejection hold, so the next
    /// export writes the note again.
    pub(super) fn block_deletions(&self, deleted: &[String]) {
        if deleted.is_empty() {
            return;
        }
        let detected_at = (self.now)();
        let mut state = self.shared.lock();
        for path in deleted {
            state.blocked_deletions.push(BlockedVaultDeletion::new(path.clone(), detected_at));
            state.baselines.forget_path(path);
            state.read_texts.forget(path);
            state.holds.release(path);
        }
    }
}
