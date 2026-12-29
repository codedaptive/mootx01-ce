use crate::ep_ready_state::EpReadyState;
use crate::provider_catalog::ProviderCatalog;
use crate::provider_install::ProviderInstall;
use crate::ready_plugin_path::ready_plugin_path;

pub(crate) fn install_plugin(catalog: &dyn ProviderCatalog, name: &str) -> ProviderInstall {
    let state = match catalog.ready_state(name) {
        Ok(Some(state)) => state,
        Ok(None) => return ProviderInstall::Absent,
        Err(hresult) => return ProviderInstall::Failed(hresult),
    };
    if state != EpReadyState::Ready {
        match catalog.ensure_ready(name) {
            Ok(Some(())) => {}
            Ok(None) => return ProviderInstall::Absent,
            Err(hresult) => return ProviderInstall::Failed(hresult),
        }
    }
    ready_plugin_path(catalog, name).map_or(ProviderInstall::NotReady, ProviderInstall::Ready)
}

#[cfg(test)]
#[path = "install_plugin_tests.rs"]
mod tests;
