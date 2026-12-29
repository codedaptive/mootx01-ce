use std::path::Path;

use super::chroma_adapter::MemPalaceChromaAdapter;
use super::chroma_relative_path::CHROMA_RELATIVE_PATH;
use super::knowledge_graph_notes::knowledge_graph_notes;
use super::knowledge_graph_relative_path::KNOWLEDGE_GRAPH_RELATIVE_PATH;
use super::mem_palace_import_budget::MemPalaceImportBudget;
use super::tunnel_notes::tunnel_notes;
use super::tunnels_relative_path::TUNNELS_RELATIVE_PATH;
use crate::error::VaultKitError;
use crate::note_ir::NoteIR;
use crate::vault_adapter::VaultAdapter;

impl VaultAdapter for MemPalaceChromaAdapter {
    /// Read one whole palace into canonical notes.
    ///
    /// `vault_path` is the PALACE ROOT directory (e.g. `~/.mempalace`),
    /// containing `palace/chroma.sqlite3` (required), `tunnels.json`
    /// (optional), and `knowledge_graph.sqlite3` (optional). Returns one
    /// `NoteIR` per chroma row, tunnel, KG entity, and KG triple — sorted
    /// by `stable_source_key` bytes (`str` ordering IS byte order).
    fn to_ir(&self, vault_path: &Path) -> Result<Vec<NoteIR>, VaultKitError> {
        let chroma_path = vault_path.join(CHROMA_RELATIVE_PATH);
        if !chroma_path.exists() {
            return Err(VaultKitError::AdapterError(format!(
                "MemPalace chroma store not found at {}",
                chroma_path.display()
            )));
        }

        // ONE budget for the whole palace: the row and byte ceilings are
        // totals for this import, not a fresh allowance per store.
        let mut budget = MemPalaceImportBudget::new(self.limits);

        let mut notes = self.chroma_notes(&chroma_path, &mut budget)?;
        notes.extend(tunnel_notes(
            &vault_path.join(TUNNELS_RELATIVE_PATH),
            &mut budget,
        )?);
        notes.extend(knowledge_graph_notes(
            &vault_path.join(KNOWLEDGE_GRAPH_RELATIVE_PATH),
            &mut budget,
        )?);

        // Deterministic order by stable_source_key bytes.
        notes.sort_by(|a, b| a.stable_source_key.cmp(&b.stable_source_key));
        Ok(notes)
    }

    /// MemPalace is an external SOURCE store: this adapter is import-only.
    /// Writing notes back into a live ChromaDB file would bypass
    /// MemPalace's own write path (embeddings, dedup, sweeper) and corrupt
    /// the palace, so the write direction is rejected loudly rather than
    /// half-done.
    fn from_ir(&self, _notes: &[NoteIR], _vault_path: &Path) -> Result<(), VaultKitError> {
        Err(VaultKitError::AdapterError(
            "MemPalaceChromaAdapter is read-only: MemPalace is an external source; writes go through MemPalace itself"
                .to_owned(),
        ))
    }
}
