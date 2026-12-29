//! Reading one recall setting off the coordinator, and its status data.
use serde_json::{json, Value};

use genius_locus_kit::recall_settings::RecallSettings;

use super::reading::Reading;
use super::V2RecallSetting;

impl Reading {
    pub(super) fn of(
        setting: V2RecallSetting,
        settings: &RecallSettings,
        coord: &genius_locus_kit::coordinator::EstateCoordinator,
    ) -> Self {
        let value_of = |s: &RecallSettings| -> &'static str {
            match setting {
                V2RecallSetting::Effort => s.effective_effort().as_str(),
                V2RecallSetting::CandidatePick => s.effective_pick().as_str(),
            }
        };
        let value = value_of(settings);
        let origin = match setting {
            V2RecallSetting::Effort => if settings.effort.is_none() { "default" } else { "setting" },
            V2RecallSetting::CandidatePick => if settings.candidate_pick.is_none() { "default" } else { "setting" },
        };
        let persisted = match coord.persisted_recall_settings() {
            Ok(Some(held)) => Some(value_of(&held)),
            Ok(None) => None,
            Err(_) => Some("refused"),
        }
        .filter(|held| *held != value);
        Self { value, origin, persisted }
    }

    /// The status tool's data: `{<setting key>, origin, persisted?}`.
    pub(super) fn data(&self, setting: V2RecallSetting) -> Value {
        let mut data = serde_json::Map::new();
        data.insert(setting.key().to_owned(), json!(self.value));
        data.insert("origin".to_owned(), json!(self.origin));
        if let Some(held) = self.persisted {
            data.insert("persisted".to_owned(), json!(held));
        }
        Value::Object(data)
    }
}
