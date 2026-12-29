//! `VaultBridge::with_withholding_adapter`: the constructor over a
//! `WithholdingVaultAdapter`.

use std::sync::{Arc, Mutex};

use super::bridge_adapter::BridgeAdapter;
use super::VaultBridge;
use crate::drawer_mapping::DrawerMapping;
use crate::withholding_vault_adapter::WithholdingVaultAdapter;
use genius_locus_kit::coordinator::EstateCoordinator;

impl VaultBridge {
    pub(crate) fn with_withholding_adapter(
        coordinator: Arc<Mutex<EstateCoordinator>>,
        adapter: Box<dyn WithholdingVaultAdapter>,
        mapping: DrawerMapping,
    ) -> Self {
        Self { coordinator, adapter: BridgeAdapter::Withholding(adapter), mapping }
    }
}
