//! `from_ir_withholding`: `ObsidianAdapter`'s withholding write, for the
//! integration tests.

use std::collections::HashSet;
use std::path::Path;

use crate::error::VaultKitError;
use crate::note_ir::NoteIR;
use crate::obsidian_adapter::ObsidianAdapter;
use crate::vault_adapter::VaultProgress;
use crate::withholding_vault_adapter::WithholdingVaultAdapter;

/// Write `notes` under `vault_path` through `adapter`, leaving the note paths
/// in `withholding` untouched (`WithholdingVaultAdapter::from_ir_withholding`).
pub fn from_ir_withholding(
    adapter: &ObsidianAdapter,
    notes: &[NoteIR],
    vault_path: &Path,
    progress: Option<&VaultProgress<'_>>,
    withholding: &HashSet<String>,
) -> Result<(), VaultKitError> {
    adapter.from_ir_withholding(notes, vault_path, progress, withholding)
}
