use std::path::PathBuf;

use crate::ep_ready_state::EpReadyState;

pub(crate) trait ProviderCatalog {
    fn ready_state(&self, name: &str) -> Result<Option<EpReadyState>, i32>;
    fn ensure_ready(&self, name: &str) -> Result<Option<()>, i32>;
    fn library_path(&self, name: &str) -> Option<PathBuf>;
}
