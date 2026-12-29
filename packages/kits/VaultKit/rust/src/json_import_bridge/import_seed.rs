use crate::error::VaultKitError;
use genius_locus_kit::handle::EstateHandle;

use super::{JsonImportBridge, JsonImportReport, SeedImportRequest};


impl JsonImportBridge {
    pub fn import_seed(
        &mut self,
        seed_path: &std::path::Path,
        handle: &EstateHandle,
        default_wing: Option<&str>,
        now: i64,
        progress: Option<&crate::vault_adapter::VaultProgress<'_>>,
        mode: genius_locus_kit::EncodeSpeed,
    ) -> Result<JsonImportReport, VaultKitError> {
        self.import_seed_windowed(SeedImportRequest {
            seed_path,
            handle,
            default_wing,
            now,
            progress,
            mode,
            window_size: crate::import_policy::BULK_WINDOW,
        })
    }
}
