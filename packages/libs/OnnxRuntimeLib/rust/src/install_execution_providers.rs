use crate::install_plugin::install_plugin;
use crate::provider_catalog::ProviderCatalog;
use crate::provider_install::ProviderInstall;
use crate::system_catalog::system_catalog;
use crate::win_ml_plugin_providers::WIN_ML_PLUGIN_PROVIDERS;
use crate::{initialize, OnnxRuntimeError};

pub fn install_execution_providers() -> Result<Vec<(&'static str, ProviderInstall)>, OnnxRuntimeError> {
    let loaded = initialize(None)?;
    let catalog = loaded.parent().and_then(system_catalog);
    Ok(provider_outcomes(catalog.as_deref(), cfg!(windows)))
}

fn provider_outcomes(catalog: Option<&dyn ProviderCatalog>, windows: bool) -> Vec<(&'static str, ProviderInstall)> {
    match catalog {
        Some(catalog) => WIN_ML_PLUGIN_PROVIDERS.iter().map(|name| (*name, install_plugin(catalog, name))).collect(),
        None if windows => WIN_ML_PLUGIN_PROVIDERS.iter().map(|name| (*name, ProviderInstall::Absent)).collect(),
        None => Vec::new(),
    }
}

#[cfg(test)]
#[path = "install_execution_providers_tests.rs"]
mod tests;
