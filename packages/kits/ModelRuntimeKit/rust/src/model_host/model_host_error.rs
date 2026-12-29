use super::ModelLoadState;

/// Why a hosted model did not run.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ModelHostError {
    /// No loader for the model in this process.
    NotHosted(String),
    /// The model is waiting or off (`ModelHost::load_states`).
    Unavailable { model: String, state: ModelLoadState, reason: Option<String> },
    /// A loader's answer: the Neural Engine refused `model` (its model id, or a
    /// fact-chain model's load label) in this process.
    EngineRefused { model: String, reason: String },
    /// A loader's or a model's failure.
    Failed(String),
    /// A backend load in flight when `ModelHost::unload_all_within`, or
    /// `ModelHost::unload_backend` for its package, ran: discarded, its package id given. Nothing was stored or recorded for it.
    Unloaded(String),
}
