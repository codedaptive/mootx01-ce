use std::path::Path;

use genius_locus_kit::handle::EstateHandle;
use genius_locus_kit::EncodeSpeed;

use crate::error::VaultKitError;
use crate::vault_bridge::{ImportReport, VaultBridge};

pub fn import_vault_in_window(
    bridge: &mut VaultBridge,
    vault_path: &Path,
    handle: &EstateHandle,
    now: i64,
    window: &mut dyn FnMut(),
    between: &mut dyn FnMut(),
) -> Result<ImportReport, VaultKitError> {
    bridge.import_vault_in_window(
        vault_path,
        handle,
        now,
        None,
        EncodeSpeed::Foreground,
        Some(window),
        Some(between),
    )
}
