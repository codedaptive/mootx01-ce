use super::V2RecallSetting;

/// A set call: `{<key>: value}`, the value required and validated against the
/// setting's values.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct V2RecallSettingSetRequest {
    pub setting: V2RecallSetting,
    pub value: String,
}
