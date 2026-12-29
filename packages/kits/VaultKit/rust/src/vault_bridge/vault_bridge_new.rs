//! `VaultBridge::new`.

use std::sync::{Arc, Mutex};

use super::{BridgeAdapter, VaultBridge};
use crate::drawer_mapping::DrawerMapping;
use crate::vault_adapter::VaultAdapter;
use genius_locus_kit::coordinator::EstateCoordinator;

impl VaultBridge {
    pub fn new(
        coordinator: Arc<Mutex<EstateCoordinator>>,
        adapter: Box<dyn VaultAdapter>,
        mapping: DrawerMapping,
    ) -> Self {
        Self { coordinator, adapter: BridgeAdapter::Plain(adapter), mapping }
    }
}
