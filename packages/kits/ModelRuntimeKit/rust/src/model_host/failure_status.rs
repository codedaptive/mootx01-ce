use super::{GPU_FIRST_HINT, ModelHostError, ModelLoadState, ModelLoadStatus};

pub(super) fn failure_status(model: &str, failure: &ModelHostError) -> ModelLoadStatus {
    match failure {
        ModelHostError::EngineRefused { model: refused, reason } => ModelLoadStatus { model: model.into(),
            state: ModelLoadState::Waiting, unit: None,
            reason: Some(format!("{reason}; {GPU_FIRST_HINT}{refused}\"")) },
        ModelHostError::Unavailable { state: ModelLoadState::Waiting, reason, .. } => ModelLoadStatus { model: model.into(),
            state: ModelLoadState::Waiting, unit: None, reason: reason.clone() },
        other => ModelLoadStatus { model: model.into(), state: ModelLoadState::Off, unit: None,
            reason: Some(match other {
                ModelHostError::Failed(reason) => reason.clone(),
                ModelHostError::NotHosted(_) => "not hosted by this process".into(),
                other => other.to_string(),
            }) },
    }
}
