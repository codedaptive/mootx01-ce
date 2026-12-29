use crate::{ModelHost, ModelLoadState};

/// The wire code of `model`'s load state: `waiting`, `modelOff`, else none.
pub(super) fn code(model: &str, host: &ModelHost) -> Option<String> {
    match host.load_states().into_iter().find(|s| s.model == model).map(|s| s.state) {
        Some(ModelLoadState::Waiting) => Some("waiting".into()),
        Some(ModelLoadState::Off) => Some("modelOff".into()),
        _ => None,
    }
}
