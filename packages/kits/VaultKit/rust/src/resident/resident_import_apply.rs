//! `ServiceInner`'s import write: the screened notes into the estate, then
//! the baselines the import establishes.

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use genius_locus_kit::EncodeSpeed;
use uuid::Uuid;

use super::inbound_lineage_ids::inbound_lineage_ids;
use super::resident_import_snapshot_adapter::ResidentImportSnapshotAdapter;
use super::resident_manifest_stamps::ResidentManifestStamps;
use super::service_inner::ServiceInner;
use super::synced_note::SyncedNote;
use crate::drawer_mapping::DrawerMapping;
use crate::error::VaultKitError;
use crate::note_ir::NoteIR;
use crate::vault_bridge::VaultBridge;

impl ServiceInner {
    /// Import `imports` through a `VaultBridge` over their snapshot, in the
    /// background encode mode, stamped `now`: filtered to `scope`, or the
    /// whole snapshot when `scope` is `None`. Returns the drawers written or
    /// updated.
    pub(super) fn import_snapshot(
        &self,
        imports: Vec<NoteIR>,
        scope: Option<&HashSet<String>>,
        now: i64,
    ) -> Result<usize, VaultKitError> {
        let adapter = Box::new(ResidentImportSnapshotAdapter { notes: imports });
        let vault_path = self.files.vault_path();
        let mut bridge = VaultBridge::new(Arc::clone(&self.coordinator), adapter, DrawerMapping::default());
        let report = match scope {
            Some(paths) => {
                bridge.import_vault_filtered(vault_path, paths, &self.handle, now, None, EncodeSpeed::Background)?
            }
            None => bridge.import_vault(vault_path, &self.handle, now, None, EncodeSpeed::Background)?,
        };
        Ok(report.drawers_written + report.drawers_updated)
    }

    /// Set the baseline of each imported note's believed drawer whose body is
    /// the note's body. Only such a drawer establishes agreement: a skipped,
    /// tombstoned or rejected explicit identity is not a sync. A lineage
    /// synced at another path keeps its baseline: a rename or copy never moves
    /// the baseline path, only an export does. Each baseline set is stamped in
    /// `stamps` with its path, its text and the drawer's row id.
    pub(super) fn set_import_baselines(
        &self,
        imports: &[NoteIR],
        texts: &HashMap<String, String>,
        stamps: &mut ResidentManifestStamps,
    ) -> Result<(), VaultKitError> {
        let lineages: HashSet<Uuid> = imports.iter().flat_map(inbound_lineage_ids).collect();
        let drawers = self.drawers_carrying(&lineages.into_iter().collect::<Vec<_>>())?;
        let mut state = self.shared.lock();
        for note in imports {
            let path = format!("{}.md", note.stable_source_key);
            let Some(text) = texts.get(&path) else { continue };
            let lineages = inbound_lineage_ids(note);
            let body = note.flattened_body();
            let agreed = drawers.iter().filter(|drawer| {
                lineages.contains(&drawer.lineage_id) && drawer.is_currently_believed() && drawer.content == body
            });
            for drawer in agreed {
                if state.baselines.synced(drawer.lineage_id).is_some_and(|synced| synced.vault_path != path) {
                    continue;
                }
                stamps.stamp(&path, text, Some(drawer.id.clone()));
                let synced =
                    SyncedNote { estate_content: drawer.content.clone(), vault_path: path.clone(), vault_text: text.clone() };
                state.baselines.set_baseline(synced, drawer.lineage_id);
            }
        }
        Ok(())
    }
}
