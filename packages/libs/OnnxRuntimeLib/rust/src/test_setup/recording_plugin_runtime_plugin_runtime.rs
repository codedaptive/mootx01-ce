use std::collections::BTreeMap;
use std::path::Path;

use super::recording_plugin_runtime::RecordingPluginRuntime;
use crate::ep_device_summary::EpDeviceSummary;
use crate::plugin_runtime::PluginRuntime;
use crate::OnnxRuntimeError;

impl PluginRuntime for RecordingPluginRuntime {
    fn register_library(&mut self, registration_name: &str, path: &Path) -> Result<(), OnnxRuntimeError> {
        self.log.push(format!("register {registration_name} {}", path.display()));
        self.register_error.map_or(Ok(()), |message| Err(OnnxRuntimeError::OrtStatus { message: message.to_string() }))
    }

    fn ep_devices(&self) -> Result<Vec<EpDeviceSummary>, OnnxRuntimeError> {
        Ok(self.devices.clone())
    }

    fn append_device(&mut self, device_index: usize, options: &BTreeMap<String, String>) -> Result<(), OnnxRuntimeError> {
        self.log.push(format!("append {device_index} {options:?}"));
        Ok(())
    }
}
