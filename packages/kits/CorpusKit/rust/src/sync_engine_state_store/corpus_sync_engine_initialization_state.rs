/// Durable progress of the composition's public engine initialization.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CorpusSyncEngineInitializationState { InitializationIntent, Initialized }
