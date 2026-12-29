//! `WithholdingVaultAdapterSeam`: the crate-internal `WithholdingVaultAdapter`
//! trait as a public one, so an integration test's own adapter can withhold.

use std::collections::HashSet;
use std::path::Path;

use crate::error::VaultKitError;
use crate::note_ir::NoteIR;
use crate::vault_adapter::{VaultAdapter, VaultProgress};
use crate::withholding_vault_adapter::WithholdingVaultAdapter;

/// `WithholdingVaultAdapter`'s methods, with the same signatures. Every
/// implementor is a `WithholdingVaultAdapter` through the impl below, which
/// forwards each call unchanged.
pub trait WithholdingVaultAdapterSeam: VaultAdapter {
    /// As `WithholdingVaultAdapter::from_ir_withholding`.
    fn from_ir_withholding(
        &self,
        notes: &[NoteIR],
        vault_path: &Path,
        progress: Option<&VaultProgress<'_>>,
        withholding: &HashSet<String>,
    ) -> Result<(), VaultKitError>;

    /// As `WithholdingVaultAdapter::as_vault_adapter`.
    fn as_vault_adapter(&self) -> &dyn VaultAdapter;
}

impl<T: WithholdingVaultAdapterSeam> WithholdingVaultAdapter for T {
    fn from_ir_withholding(
        &self,
        notes: &[NoteIR],
        vault_path: &Path,
        progress: Option<&VaultProgress<'_>>,
        withholding: &HashSet<String>,
    ) -> Result<(), VaultKitError> {
        WithholdingVaultAdapterSeam::from_ir_withholding(self, notes, vault_path, progress, withholding)
    }

    fn as_vault_adapter(&self) -> &dyn VaultAdapter {
        WithholdingVaultAdapterSeam::as_vault_adapter(self)
    }
}
