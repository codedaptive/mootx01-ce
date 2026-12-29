use std::collections::BTreeMap;
use std::path::Path;

use crate::ep_device_summary::EpDeviceSummary;
use crate::OnnxRuntimeError;

pub(crate) trait PluginRuntime {
    fn register_library(&mut self, registration_name: &str, path: &Path) -> Result<(), OnnxRuntimeError>;
    fn ep_devices(&self) -> Result<Vec<EpDeviceSummary>, OnnxRuntimeError>;
    fn append_device(&mut self, device_index: usize, options: &BTreeMap<String, String>) -> Result<(), OnnxRuntimeError>;
}
