//! `ServiceInner::plan_imports`: what the import does with each screened note.

use std::collections::HashMap;

use locus_kit::drawer::Drawer;
use uuid::Uuid;

use super::believed_drawer::believed_drawer;
use super::conflict_decision::ConflictDecision;
use super::import_plan::ImportPlan;
use super::reconcile_report::ReconcileReport;
use super::resident_baselines::ResidentBaselines;
use super::resident_conflict::ResidentConflict;
use super::restart_inputs::RestartInputs;
use super::service_inner::ServiceInner;
use crate::canonical_index::CanonicalIndex;
use crate::note_ir::NoteIR;

impl ServiceInner {
    /// Decide each survivor in order against the current baselines, so one
    /// note's new baseline is seen by the next. A conflict is recorded at
    /// `now` and counted in `report`: a stale-path edit records the path's new
    /// stale text, and a double change sets and stamps its baseline. Returns
    /// the notes to import, whether a double change may be written back
    /// through the export privacy fence, the stamps and the stampless paths.
    ///
    /// `restart.lineages` maps a stable source key to the lineage the startup
    /// preview resolved; it is empty unless startup classification applies.
    /// Such a note with no baseline is decided by `ConflictDecision::at_restart`
    /// against `restart.manifest`, the export manifest read for the restart.
    pub(super) fn plan_imports(
        &self,
        survivors: Vec<NoteIR>,
        existing: &[Drawer],
        texts: &HashMap<String, String>,
        restart: &RestartInputs,
        now: i64,
        report: &mut ReconcileReport,
    ) -> ImportPlan {
        let mut plan = ImportPlan::default();
        let manifest_keys = CanonicalIndex::new(restart.manifest.iter().flat_map(|manifest| manifest.files.keys()));
        let mut state = self.shared.lock();
        for note in survivors {
            let path = format!("{}.md", note.stable_source_key);
            let Some(text) = texts.get(&path) else { continue };
            let (decision, row_id) = match restart_lineage(&note, &restart.lineages, &state.baselines) {
                Some(lineage) => ConflictDecision::at_restart(&note, lineage, text, restart.manifest.as_ref(), &manifest_keys, existing),
                None => with_row_id(ConflictDecision::decide(&note, text, &state.baselines, existing), existing),
            };
            match decision {
                ConflictDecision::Skip | ConflictDecision::AwaitExport => {}
                ConflictDecision::StalePathConflict { lineage, estate_content } => {
                    state.pending_conflicts.push(ResidentConflict::new(lineage, path.clone(), estate_content, now));
                    report.conflicts_resolved += 1;
                    state.baselines.record_stale_text(path, text.clone());
                }
                ConflictDecision::DoubleChange { lineage, estate_content, baseline, write_back: crosses_fence } => {
                    state.pending_conflicts.push(ResidentConflict::new(lineage, path, estate_content, now));
                    report.conflicts_resolved += 1;
                    plan.stamps.stamp(&baseline.vault_path, &baseline.vault_text, row_id);
                    state.baselines.set_baseline(baseline, lineage);
                    plan.write_back |= crosses_fence;
                }
                ConflictDecision::ImportWithoutStamp => {
                    plan.stampless_paths.push(path);
                    plan.imports.push(note);
                }
                ConflictDecision::Import => plan.imports.push(note),
            }
        }
        plan
    }
}

/// The startup lineage of `note` when it has one and no baseline: the notes
/// the restart decision is for.
fn restart_lineage(note: &NoteIR, startup_lineages: &HashMap<String, Uuid>, baselines: &ResidentBaselines) -> Option<Uuid> {
    let lineage = startup_lineages.get(&note.stable_source_key).copied()?;
    ConflictDecision::synced_baseline(note, baselines).is_none().then_some(lineage)
}

/// `decision` with, for a double change, the id of the believed row its
/// estate body comes from, the row `ConflictDecision::decide` compared.
fn with_row_id(decision: ConflictDecision, existing: &[Drawer]) -> (ConflictDecision, Option<String>) {
    let row_id = match &decision {
        ConflictDecision::DoubleChange { lineage, .. } => believed_drawer(*lineage, existing).map(|row| row.id.clone()),
        _ => None,
    };
    (decision, row_id)
}
