use std::path::Path;

use super::tunnel_record::TunnelRecord;
use super::PalaceBridge;
use crate::error::VaultKitError;
use crate::mem_palace_chroma_adapter::{
    file_byte_count, MemPalaceImportBudget, TUNNELS_RELATIVE_PATH,
};

impl PalaceBridge {

    pub(super) fn read_tunnel_records(
        &self,
        palace_root: &Path,
        budget: &mut MemPalaceImportBudget,
    ) -> Result<Vec<TunnelRecord>, VaultKitError> {
        let tunnels_path = palace_root.join(TUNNELS_RELATIVE_PATH);
        if !tunnels_path.exists() {
            return Ok(vec![]);
        }
        // Charged from the filesystem size BEFORE the file is opened, so an
        // oversized tunnels.json is never read into memory. Same constant and
        // same message as the adapter path. This is the live import path, so it
        // must carry the same bound.
        budget.charge_tunnels_file(file_byte_count(&tunnels_path), &tunnels_path)?;
        let data = std::fs::read(&tunnels_path)
            .map_err(|e| VaultKitError::AdapterError(format!("tunnels.json read: {e}")))?;
        serde_json::from_slice(&data).map_err(|e| {
            VaultKitError::AdapterError(format!("tunnels.json is malformed: {e}"))
        })
    }
}
