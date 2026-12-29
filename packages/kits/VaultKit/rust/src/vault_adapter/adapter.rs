//! `VaultAdapter`, the vault format trait; named `adapter.rs`, not `vault_adapter.rs`, so the folder module does not repeat its own name (clippy `module_inception`).

use super::vault_progress::VaultProgress;
use crate::error::VaultKitError;
use crate::note_ir::NoteIR;
use std::collections::HashSet;
use std::path::Path;

/// Vault format adapter: vault directory ⇄ `NoteIR` slice.
///
/// `Send + Sync` required so adapters can be stored in `Arc` and shared
/// across thread boundaries.
pub trait VaultAdapter: Send + Sync {
    /// Read a vault directory into canonical notes.
    ///
    /// Returns one `NoteIR` per source note, in a deterministic order
    /// (sorted by `stable_source_key`) so repeated reads and round-trip
    /// equality `to_ir(from_ir(x)) == x` are stable regardless of
    /// filesystem enumeration order.
    fn to_ir(&self, vault_path: &Path) -> Result<Vec<NoteIR>, VaultKitError>;

    /// Read a vault directory into canonical notes, restricted to a selected
    /// set of vault-relative paths.
    ///
    /// This is a trait method rather than a free function so a concrete adapter
    /// can skip the per-note read and parse for unselected notes, and so the
    /// override is reachable through a trait object. Adapters that cannot
    /// narrow their read do NOT need to implement it — the default below reads
    /// everything and filters, which is correct but pays full source cost.
    ///
    /// `including` holds vault-relative paths with forward slashes and the
    /// source's file extension (e.g. `"Chem/Benzene.md"`). Paths absent from
    /// the source are ignored. `None` reads the whole vault.
    fn to_ir_filtered(
        &self,
        vault_path: &Path,
        including: Option<&HashSet<String>>,
    ) -> Result<Vec<NoteIR>, VaultKitError> {
        let notes = self.to_ir(vault_path)?;
        let Some(selected) = including else { return Ok(notes) };
        // A note's vault-relative path is stable_source_key + ".md" — the
        // inverse of what a Markdown adapter constructs on read.
        Ok(notes
            .into_iter()
            .filter(|note| selected.contains(&format!("{}.md", note.stable_source_key)))
            .collect())
    }

    /// Write canonical notes back out to a vault directory, mirroring the
    /// folder tree carried in each note's `stable_source_key`.
    ///
    /// The directory is created if absent. The adapter writes only inside
    /// `vault_path`.
    fn from_ir(&self, notes: &[NoteIR], vault_path: &Path) -> Result<(), VaultKitError>;

    /// Write canonical notes with optional per-item progress reporting.
    ///
    /// This is a trait requirement (not merely a default-only method) so that
    /// concrete adapters can override it for real per-item firing and the
    /// override is reachable through a trait object. Adapters that do not
    /// support per-item progress do NOT need to implement this method — the
    /// default below delegates to `from_ir` and ignores the closure.
    ///
    /// Called every 100 items and at the final item with `(processed, total)`.
    fn from_ir_with_progress(
        &self,
        notes: &[NoteIR],
        vault_path: &Path,
        progress: Option<&VaultProgress<'_>>,
    ) -> Result<(), VaultKitError> {
        let _ = progress;
        self.from_ir(notes, vault_path)
    }
}
