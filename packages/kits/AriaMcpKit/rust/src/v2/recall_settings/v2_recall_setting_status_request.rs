use super::V2RecallSetting;

/// A status call: `{}` only. Any key is an invalid argument whose JSON-RPC
/// message, `data.message` and `data.correction` carry the same sentences as
/// `moot_monitoring_status`'s.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct V2RecallSettingStatusRequest {
    pub setting: V2RecallSetting,
}
