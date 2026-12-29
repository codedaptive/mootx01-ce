use ort::session::builder::SessionBuilder;

use crate::apply_win_ml_plugin::apply_win_ml_plugin;
use crate::ort_status::ort_status;
use crate::{OnnxRuntimeError, ProviderEntry, ProviderList};

pub fn apply_provider_list(builder: SessionBuilder, list: &ProviderList) -> Result<SessionBuilder, OnnxRuntimeError> {
    match &list.entry {
        ProviderEntry::BuiltIn(dispatch) => builder.with_execution_providers([dispatch.clone()]).map_err(ort_status),
        ProviderEntry::WinMlPlugin(plugin) => {
            let mut builder = builder;
            apply_win_ml_plugin(&mut builder, plugin)?;
            Ok(builder)
        }
    }
}
