use crate::{ModelHostError, ModelLoadState};

pub(crate) fn waiting_on_compile_ahead(model: &str, reason: &str) -> ModelHostError {
    ModelHostError::Unavailable { model: model.into(), state: ModelLoadState::Waiting, reason: Some(reason.into()) }
}
