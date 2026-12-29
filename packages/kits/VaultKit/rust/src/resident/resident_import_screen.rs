//! `ServiceInner`'s inbound screen: the marking and lineage screens, the
//! rejection holds they commit, and the survivors' reread.

use std::collections::{HashMap, HashSet};

use locus_kit::drawer::Drawer;
use uuid::Uuid;

use super::blocked_vault_import::BlockedVaultImport;
use super::import_stage::ImportStage;
use super::inbound_lineage_ids::inbound_lineage_ids;
use super::lineage_screen_survivors::lineage_screen_survivors;
use super::marked_survivors::marked_survivors;
use super::service_inner::ServiceInner;
use crate::error::VaultKitError;
use crate::note_ir::NoteIR;
use crate::obsidian_adapter::split_frontmatter;
use crate::sha256_hex::sha256_hex;

impl ServiceInner {
    /// Screen the notes in `scope` (`None`: the whole vault) on their marks and
    /// on the estate's restricted and secret lineages, then commit the verdict
    /// to the rejection holds, recording a blocked import for each path the
    /// holds report. Returns the survivors, the estate's rows on the marked
    /// survivors' lineages, and the clock instant the verdict was committed at.
    ///
    /// A failed read or lineage lookup returns before any hold changes.
    pub(super) fn screen_import(
        &self,
        scope: Option<&HashSet<String>>,
    ) -> Result<(Vec<NoteIR>, Vec<Drawer>, i64), VaultKitError> {
        let notes = self.files.notes(scope)?;
        let marked = marked_survivors(&notes);
        let lineages: HashSet<Uuid> = marked.iter().flat_map(inbound_lineage_ids).collect();
        self.run_import_hook(ImportStage::BeforeLineageLookup);
        let existing = self.drawers_carrying(&lineages.into_iter().collect::<Vec<_>>())?;
        let survivors = lineage_screen_survivors(marked, &existing);
        let now = (self.now)();
        let screened: HashSet<String> = notes.iter().map(|note| format!("{}.md", note.stable_source_key)).collect();
        let passed: HashSet<String> = survivors.iter().map(|note| format!("{}.md", note.stable_source_key)).collect();
        let files = &self.files;
        let mut state = self.shared.lock();
        let recorded = state.holds.apply_screen(scope, &screened, &passed, |path| {
            files.text(path).ok().map(|text| sha256_hex(text.as_bytes()))
        });
        state.blocked_imports.extend(recorded.into_iter().map(|path| BlockedVaultImport::new(path, now)));
        Ok((survivors, existing, now))
    }

    /// Each survivor's file text, keyed by its vault-relative path. A note
    /// keeps no source bytes, so each file is read once more and must parse to
    /// the screened note: the baseline text is then a text whose parse is
    /// exactly what is imported. A file changed since the screen fails the
    /// batch, which is retried with its paths.
    pub(super) fn reread_survivors(&self, survivors: &[NoteIR]) -> Result<HashMap<String, String>, VaultKitError> {
        survivors
            .iter()
            .map(|note| {
                let path = format!("{}.md", note.stable_source_key);
                let text = self.files.text(&path)?;
                let (frontmatter, body) = split_frontmatter(&text);
                if frontmatter != note.frontmatter || body != note.flattened_body() {
                    return Err(VaultKitError::AdapterError(
                        "Resident import: a vault note changed while it was read".to_owned(),
                    ));
                }
                Ok((path, text))
            })
            .collect()
    }
}
