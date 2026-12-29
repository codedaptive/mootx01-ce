use ort::session::builder::SessionBuilder;

use crate::append_plugin::append_plugin;
use crate::ort_plugin_runtime::OrtPluginRuntime;
use crate::registered_plugins::REGISTERED_PLUGINS;
use crate::win_ml_plugin::WinMlPlugin;
use crate::OnnxRuntimeError;

pub(crate) fn apply_win_ml_plugin(builder: &mut SessionBuilder, plugin: &WinMlPlugin) -> Result<(), OnnxRuntimeError> {
    let mut registered = REGISTERED_PLUGINS.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    append_plugin(&mut OrtPluginRuntime { builder }, &mut registered, plugin)
}
