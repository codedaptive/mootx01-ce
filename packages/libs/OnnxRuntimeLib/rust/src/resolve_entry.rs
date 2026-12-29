use crate::dispatch_provider::dispatch_provider;
use crate::provider_catalog::ProviderCatalog;
use crate::provider_description::ProviderDescription;
use crate::provider_platform::ProviderPlatform;
use crate::ready_plugin_path::ready_plugin_path;
use crate::{ComputeUnit, OnnxRuntimeError, ProviderEntry, WinMlPlugin};

pub(crate) fn resolve_entry(
    description: &ProviderDescription,
    platform: ProviderPlatform,
    unit: ComputeUnit,
    catalog: Option<&dyn ProviderCatalog>,
    carries: &dyn Fn(&ProviderDescription) -> Result<bool, OnnxRuntimeError>,
) -> Result<Option<ProviderEntry>, OnnxRuntimeError> {
    match (platform, description.win_ml_provider_name()) {
        (ProviderPlatform::Windows, Some(name)) => {
            Ok(ready_plugin(description, name, unit, catalog).map(ProviderEntry::WinMlPlugin))
        }
        _ => Ok(carries(description)?.then(|| ProviderEntry::BuiltIn(dispatch_provider(description)))),
    }
}

fn ready_plugin(
    description: &ProviderDescription,
    name: &'static str,
    unit: ComputeUnit,
    catalog: Option<&dyn ProviderCatalog>,
) -> Option<WinMlPlugin> {
    let library_path = ready_plugin_path(catalog?, name)?;
    let options = match description {
        ProviderDescription::VitisAi { options } => options.clone(),
        _ => Default::default(),
    };
    Some(WinMlPlugin { name, library_path, unit, options })
}

#[cfg(test)]
#[path = "resolve_entry_tests.rs"]
mod tests;
