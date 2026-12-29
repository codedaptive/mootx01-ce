//! `impl VaultAdapter for ObsidianAdapter`: the read walk and the write entry points.

use super::ObsidianAdapter;
use crate::error::VaultKitError;
use crate::note_ir::NoteIR;
use crate::vault_adapter::VaultAdapter;
use crate::withholding_vault_adapter::WithholdingVaultAdapter;
use std::collections::HashSet;
use std::path::Path;

impl VaultAdapter for ObsidianAdapter {
    // MARK: - Read: vault → IR

    fn to_ir(&self, vault_path: &Path) -> Result<Vec<NoteIR>, VaultKitError> {
        self.to_ir_filtered(vault_path, None)
    }

    /// The walk opens the vault root, then lists and opens every folder and
    /// note relative to its open parent folder without following a link
    /// (`collect_md_files`). It still visits every entry — a stat-level scan
    /// where the navigation-file guard and the link checks run — but a
    /// file outside `including` is never read from disk and never parsed. The
    /// read, the frontmatter split, and the link/tag scans are the per-note
    /// cost, so selection here is what makes a reconcile proportional to the
    /// notes that actually need importing rather than to vault size.
    fn to_ir_filtered(
        &self,
        vault_path: &Path,
        including: Option<&HashSet<String>>,
    ) -> Result<Vec<NoteIR>, VaultKitError> {
        let mut notes: Vec<NoteIR> = Vec::new();
        crate::collect_md_files::collect_md_files(vault_path, vault_path, &mut notes, including, &mut |_| {})?;
        // Deterministic order so repeated reads and round-trip equality are
        // stable regardless of filesystem enumeration order.
        notes.sort_by(|a, b| a.stable_source_key.cmp(&b.stable_source_key));
        Ok(notes)
    }

    // MARK: - Write: IR → vault

    fn from_ir(&self, notes: &[NoteIR], vault_path: &Path) -> Result<(), VaultKitError> {
        self.from_ir_with_progress(notes, vault_path, None)
    }

    /// Writes every note and its folder's `index.md` to the vault, with
    /// optional per-item progress reporting: `from_ir_withholding` with an
    /// empty withholding set (`obsidian_adapter_withholding`).
    ///
    /// Fires `progress(processed, total)` every 100 items and at the final item.
    fn from_ir_with_progress(
        &self,
        notes: &[NoteIR],
        vault_path: &Path,
        progress: Option<&crate::vault_adapter::VaultProgress<'_>>,
    ) -> Result<(), VaultKitError> {
        self.from_ir_withholding(notes, vault_path, progress, &HashSet::new())
    }
}
