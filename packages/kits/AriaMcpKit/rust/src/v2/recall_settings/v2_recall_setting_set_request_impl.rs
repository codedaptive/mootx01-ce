//! Decoding of a recall-setting set call against the setting's values.
use serving_lib::JsonValue;
use crate::v2::codec::{required_string, strict_object, V2DecodeResult, V2InvalidArgument};

use super::{V2RecallSetting, V2RecallSettingSetRequest};

impl V2RecallSettingSetRequest {
    pub fn decode(setting: V2RecallSetting, value: &JsonValue) -> V2DecodeResult<Self> {
        let key = setting.key();
        let object = strict_object(value, [key])?;
        let value = required_string(object, key)?.to_owned();
        let allowed = setting.allowed();
        if !allowed.contains(&value) {
            return Err(V2InvalidArgument::new(format!("$.{key}"), format!("{key} must be one of {}", allowed.join(", ")))
                .allowed(allowed)
                .correction(format!("Pass one of the allowed values; {} shows the current value.", setting.status_tool_name())));
        }
        Ok(Self { setting, value })
    }
}
