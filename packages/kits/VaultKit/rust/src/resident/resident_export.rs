//! `ServiceInner::write_estate_to_vault`: the estate written to the vault
//! through the export privacy fence.

use std::sync::Arc;

use super::reconcile_report::ReconcileReport;
use super::resident_export_record::ResidentExportRecord;
use super::resident_export_recorder_adapter::ResidentExportRecorderAdapter;
use super::resident_manifest_stamps::ResidentManifestStamps;
use super::service_inner::ServiceInner;
use super::synced_note::SyncedNote;
use crate::drawer_mapping::DrawerMapping;
use crate::vault_bridge::VaultBridge;
use crate::vault_export_scope::VaultExportScope;

impl ServiceInner {
    /// Export through the exportable privacy fence, stamped `now`, withholding
    /// the paths the inbound screen holds. Held notes keep their vault text and
    /// get no export baseline or receipt entry; the full note set still
    /// supplies links and folder indexes. The report counts the notes
    /// exported; a failed export counts none.
    ///
    /// Just before the write, each projected note's file is read and compared
    /// with the text the service last read or wrote there
    /// (`ResidentReadTexts`). A note whose file differs is withheld as a held
    /// note is and marked skipped, so the next import that reads it decides it
    /// (a vault-only edit imports, a double change records a conflict): only
    /// an edit made between that read and the replace is still overwritten.
    ///
    /// Each written note's baseline becomes its rendered text and estate body,
    /// and that text becomes its read text. When the whole vault write
    /// returns, no file is read back after it, so an edit made after the write
    /// is never taken as agreed; a receipt failure after the writes still
    /// refreshes the baselines. When the vault write fails
    /// partway (a note or folder index write), a note refreshes only if its
    /// file reads back as exactly its rendered text. Renames write the new
    /// path without deleting the old.
    ///
    /// Each rendered path's manifest row id is pre-cleared before the write;
    /// each path given a baseline is then stamped with its rendered text and
    /// the id of the row it was rendered from (the projection's
    /// `drawer_id_by_lineage`), once the baselines are set.
    pub(super) fn write_estate_to_vault(&self, now: i64) -> ReconcileReport {
        let record = Arc::new(ResidentExportRecord::at(now));
        let (withholding, read_texts) = {
            let state = self.shared.lock();
            (state.holds.withholding_paths(), state.read_texts.clone())
        };
        let adapter = Box::new(ResidentExportRecorderAdapter { record: Arc::clone(&record), files: Arc::clone(&self.files) });
        let sync_count = VaultBridge::with_withholding_adapter(Arc::clone(&self.coordinator), adapter, DrawerMapping::default())
            .export_withholding_observing(
                &self.handle,
                self.files.vault_path(),
                now,
                VaultExportScope::Exportable,
                None,
                &withholding,
                &|projection| {
                    record.projected(projection.drawer_id_by_lineage.clone());
                    let paths: Vec<String> = projection
                        .notes
                        .iter()
                        .map(|note| format!("{}.md", note.stable_source_key))
                        .filter(|path| !withholding.contains(path))
                        .collect();
                    let changed = read_texts.changed_since_read(&paths, self.files.as_ref());
                    record.skip(changed.clone());
                    changed
                },
            )
            .map_or(0, |report| report.notes_exported);
        let (notes, written) = record.snapshot();
        let agreed: Vec<_> = notes
            .into_iter()
            .filter(|note| written || self.files.text(&note.vault_path).is_ok_and(|text| text == note.text))
            .collect();
        let mut stamps = ResidentManifestStamps::default();
        let mut state = self.shared.lock();
        state.read_texts.skip(record.skipped());
        for note in agreed {
            stamps.stamp(&note.vault_path, &note.text, record.drawer_id(note.lineage_id));
            state.read_texts.wrote(note.vault_path.clone(), note.text.clone());
            let synced = SyncedNote { estate_content: note.estate_content, vault_path: note.vault_path, vault_text: note.text };
            state.baselines.set_baseline(synced, note.lineage_id);
        }
        drop(state);
        stamps.commit(self.files.as_ref(), now);
        ReconcileReport { sync_count, ..ReconcileReport::default() }
    }
}
