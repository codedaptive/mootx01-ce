//! `BridgeAdapter`: the vault adapter a `VaultBridge` holds, and whether it
//! can withhold paths on export. Its views are in `bridge_adapter_views`.

use crate::vault_adapter::VaultAdapter;
use crate::withholding_vault_adapter::WithholdingVaultAdapter;

/// The bridge's adapter. `Plain` exports only with an empty withholding set;
/// `Withholding` receives the set with the full projection.
pub(super) enum BridgeAdapter {
    Plain(Box<dyn VaultAdapter>),
    Withholding(Box<dyn WithholdingVaultAdapter>),
}
