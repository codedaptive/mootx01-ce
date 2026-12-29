//! `with_withholding_adapter`: a `VaultBridge` over a test's withholding
//! adapter.

use std::sync::{Arc, Mutex};

use genius_locus_kit::coordinator::EstateCoordinator;

use super::withholding_vault_adapter_seam::WithholdingVaultAdapterSeam;
use crate::drawer_mapping::DrawerMapping;
use crate::vault_bridge::VaultBridge;

pub fn with_withholding_adapter<A: WithholdingVaultAdapterSeam + 'static>(
    coordinator: Arc<Mutex<EstateCoordinator>>,
    adapter: Box<A>,
    mapping: DrawerMapping,
) -> VaultBridge {
    VaultBridge::with_withholding_adapter(coordinator, adapter, mapping)
}
