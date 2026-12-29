//! `WithholdingVaultAdapter`: a vault adapter that can leave held note paths
//! untouched on export.

use crate::error::VaultKitError;
use crate::note_ir::NoteIR;
use crate::vault_adapter::{VaultAdapter, VaultProgress};
use std::collections::HashSet;
use std::path::Path;

/// A vault adapter that can leave held note paths untouched on export.
///
/// `VaultBridge` exports with a non-empty withholding set only through an adapter
/// of this kind, and refuses the export before writing anything otherwise.
pub(crate) trait WithholdingVaultAdapter: VaultAdapter {
    /// Write every note except those at the withheld vault-relative paths.
    /// The full note set still supplies link resolution and folder indexes, so a
    /// withheld note's links and index entries render as in an export without holds.
    ///
    /// - `notes`: the full projection.
    /// - `vault_path`: the root directory to write under.
    /// - `progress`: optional per-item progress callback.
    /// - `withholding`: vault-relative note paths (e.g. `"Chem/Benzene.md"`) to leave unwritten.
    fn from_ir_withholding(
        &self,
        notes: &[NoteIR],
        vault_path: &Path,
        progress: Option<&VaultProgress<'_>>,
        withholding: &HashSet<String>,
    ) -> Result<(), VaultKitError>;

    /// This adapter as a plain `VaultAdapter`. The crate's minimum Rust (1.75)
    /// has no trait-object upcasting, so each implementor returns `self`.
    fn as_vault_adapter(&self) -> &dyn VaultAdapter;
}
