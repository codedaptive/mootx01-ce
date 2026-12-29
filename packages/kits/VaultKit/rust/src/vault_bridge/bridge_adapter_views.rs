//! `BridgeAdapter`'s two views: the plain `VaultAdapter`, and the
//! `WithholdingVaultAdapter` when it is one.

use super::bridge_adapter::BridgeAdapter;
use crate::vault_adapter::VaultAdapter;
use crate::withholding_vault_adapter::WithholdingVaultAdapter;

impl BridgeAdapter {
    /// The adapter as a plain `VaultAdapter`, for reads and plain writes.
    pub(super) fn vault_adapter(&self) -> &dyn VaultAdapter {
        match self {
            Self::Plain(adapter) => adapter.as_ref(),
            Self::Withholding(adapter) => adapter.as_vault_adapter(),
        }
    }

    /// The adapter as a `WithholdingVaultAdapter`, when it is one.
    pub(super) fn withholding(&self) -> Option<&dyn WithholdingVaultAdapter> {
        match self {
            Self::Plain(_) => None,
            Self::Withholding(adapter) => Some(adapter.as_ref()),
        }
    }
}
