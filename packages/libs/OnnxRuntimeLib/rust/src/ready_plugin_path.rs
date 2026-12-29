use std::path::PathBuf;

use crate::ep_ready_state::EpReadyState;
use crate::provider_catalog::ProviderCatalog;

pub(crate) fn ready_plugin_path(catalog: &dyn ProviderCatalog, name: &str) -> Option<PathBuf> {
    match catalog.ready_state(name) {
        Ok(Some(EpReadyState::Ready)) => catalog.library_path(name),
        Ok(Some(EpReadyState::NotReady | EpReadyState::NotPresent) | None) | Err(_) => None,
    }
}

#[cfg(test)]
#[path = "ready_plugin_path_tests.rs"]
mod tests;
