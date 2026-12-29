use ort::execution_providers::ExecutionProviderDispatch;

use crate::WinMlPlugin;

#[derive(Clone, Debug)]
pub enum ProviderEntry {
    BuiltIn(ExecutionProviderDispatch),
    WinMlPlugin(WinMlPlugin),
}
