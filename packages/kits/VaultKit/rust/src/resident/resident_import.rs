//! `ServiceInner::import_vault_to_estate`: the import cycle, vault to estate.

use std::collections::HashSet;

use locus_kit::drawer::Drawer;

use super::blocked_vault_import::BlockedVaultImport;
use super::blocked_vault_import_reason::BlockedVaultImportReason;
use super::failed_import::FailedImport;
use super::import_stage::ImportStage;
use super::reconcile_report::ReconcileReport;
use super::resident_manifest_stamps::ResidentManifestStamps;
use super::restart_inputs::RestartInputs;
use super::service_inner::ServiceInner;
use crate::error::VaultKitError;
use crate::note_ir::NoteIR;

impl ServiceInner {
    /// Import a screened snapshot of vault notes into the estate, including
    /// any outstanding failed scope. `None` screens the whole vault; otherwise
    /// only `paths` and the failed paths are screened.
    ///
    /// Only after both the marking and the lineage screen complete are the
    /// rejected paths held against export (`RejectionHolds::apply_screen`); a
    /// failed lineage lookup leaves every hold untouched. A survivor whose file
    /// no longer parses to its screened note fails the batch before any
    /// survivor imports or records a conflict; the completed screen's holds
    /// still apply. Each survivor is then decided by `ConflictDecision`: a
    /// conflict is recorded at the screen's clock instant, and an exportable
    /// double change is written back through the export privacy fence once no
    /// import failure stands. An import sets a lineage's baseline only when the
    /// lineage has none or is synced at that path: only an export moves it.
    ///
    /// `classify_startup_notes`, or an outstanding failure that required it,
    /// reads the export manifest and decides each note with no baseline that
    /// the startup preview maps to a lineage by `RestartDecision`: a usable stamp records a double change as a conflict
    /// (estate kept, write-back when exportable), imports a vault-only change,
    /// and skips an estate-only or no change (S-36). Without a usable stamp,
    /// S-35's row rules decide: a body matching only a superseded row waits
    /// for the startup export, and a body matching no row of a lineage that
    /// has rows imports and, once the import returns, is recorded as a
    /// `BlockedVaultImport` with `ImportedWithoutStamp`, holding nothing.
    /// Outside startup classification, a survivor at a path an export skipped
    /// because its file changed after the service read it
    /// (`ResidentReadTexts`) is decided the same way when it has no baseline;
    /// every other note takes the ordinary decision.
    ///
    /// Each survivor's reread text becomes its path's read text before the
    /// import hook runs; a successful import settles the skipped paths it
    /// read, and a failed one settles none.
    ///
    /// A failure records `FailedImport` with the merged scope and a new
    /// generation; a success clears only the failure it retried, so an older
    /// in-flight success never clears a newer failure. The report keeps the
    /// counts reached before a failure.
    pub(super) fn import_vault_to_estate(&self, paths: Option<Vec<String>>, classify_startup_notes: bool) -> ReconcileReport {
        let (retried, classify, scope) = {
            let state = self.shared.lock();
            let failure = state.failed_import.as_ref();
            (
                failure.map(|failure| failure.generation),
                classify_startup_notes || failure.is_some_and(|failure| failure.classify_startup_notes),
                FailedImport::import_paths(failure, paths.map(|paths| paths.into_iter().collect())),
            )
        };
        let mut report = ReconcileReport::default();
        let outcome = self.import_scope(scope.as_ref(), classify, &mut report);
        let mut state = self.shared.lock();
        match outcome {
            Ok(write_back_at) => {
                if state.failed_import.as_ref().map(|failure| failure.generation) == retried {
                    state.failed_import = None;
                }
                let write_back_at = write_back_at.filter(|_| state.failed_import.is_none());
                drop(state);
                if let Some(now) = write_back_at {
                    self.write_estate_to_vault(now);
                }
            }
            Err(_) => {
                let paths = FailedImport::import_paths(state.failed_import.as_ref(), scope);
                let generation = state.next_generation();
                state.failed_import = Some(FailedImport { paths, generation, classify_startup_notes: classify });
            }
        }
        report
    }

    /// The import's fallible body: screen, reread, decide, pre-clear the
    /// imports' manifest row ids, import, record the stampless imports, then
    /// set and stamp the imported baselines and commit the cycle's stamps,
    /// before any write-back export stamps its own. `Some(now)` when an
    /// exportable double change needs its write-back, with the instant the
    /// screen read.
    fn import_scope(
        &self,
        scope: Option<&HashSet<String>>,
        classify: bool,
        report: &mut ReconcileReport,
    ) -> Result<Option<i64>, VaultKitError> {
        let (survivors, existing, now) = self.screen_import(scope)?;
        let texts = self.reread_survivors(&survivors)?;
        self.shared.lock().read_texts.record_reads(&texts);
        let restart = self.restart_inputs(&survivors, &existing, classify);
        self.run_import_hook(ImportStage::BeforeImport);
        let mut plan = self.plan_imports(survivors, &existing, &texts, &restart, now, report);
        ResidentManifestStamps::preclear(&plan.import_texts(&texts), self.files.as_ref(), now);
        report.sync_count = self.import_snapshot(plan.imports.clone(), scope, now)?;
        // Recorded for the operator only: no hold, so export to the path goes on (S-545).
        self.shared.lock().blocked_imports.extend(plan.stampless_paths.into_iter().map(|path| {
            BlockedVaultImport::with_reason(path, now, BlockedVaultImportReason::ImportedWithoutStamp)
        }));
        self.set_import_baselines(&plan.imports, &texts, &mut plan.stamps)?;
        plan.stamps.commit(self.files.as_ref(), now);
        self.shared.lock().read_texts.settle(texts.keys());
        Ok(plan.write_back.then_some(now))
    }

    /// What `survivors` with no baseline are decided against by
    /// `RestartDecision`: every previewed lineage under `classify`, otherwise
    /// only those of survivors at a path an export skipped. Empty, with no
    /// manifest read, when neither applies.
    fn restart_inputs(&self, survivors: &[NoteIR], existing: &[Drawer], classify: bool) -> RestartInputs {
        let skipped: HashSet<String> = {
            let state = self.shared.lock();
            survivors
                .iter()
                .map(|note| format!("{}.md", note.stable_source_key))
                .filter(|path| state.read_texts.is_skipped(path))
                .collect()
        };
        if !classify && skipped.is_empty() {
            return RestartInputs::default();
        }
        let mut lineages = self.startup_mapped_lineages(survivors, existing);
        if !classify {
            lineages.retain(|key, _| skipped.contains(&format!("{key}.md")));
        }
        RestartInputs { lineages, manifest: ResidentManifestStamps::read_for_restart(self.files.as_ref()) }
    }
}
