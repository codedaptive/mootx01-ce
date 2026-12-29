use std::collections::BTreeSet;

use crate::plugin_runtime::PluginRuntime;
use crate::select_ep_device::select_ep_device;
use crate::win_ml_plugin::WinMlPlugin;
use crate::OnnxRuntimeError;

pub(crate) fn append_plugin(
    runtime: &mut dyn PluginRuntime,
    registered: &mut BTreeSet<String>,
    plugin: &WinMlPlugin,
) -> Result<(), OnnxRuntimeError> {
    if !registered.contains(plugin.name) {
        runtime.register_library(plugin.name, &plugin.library_path)?;
        registered.insert(plugin.name.to_string());
    }
    let devices = runtime.ep_devices()?;
    let index = select_ep_device(&devices, plugin.name, plugin.unit.hardware_device_type()).ok_or_else(|| {
        OnnxRuntimeError::NoProviderDevice { provider: plugin.name.to_string(), unit: plugin.unit }
    })?;
    runtime.append_device(index, &plugin.options)
}

#[cfg(test)]
#[path = "append_plugin_tests.rs"]
mod tests;
