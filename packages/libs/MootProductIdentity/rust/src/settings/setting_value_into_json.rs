use super::SettingValue;

impl SettingValue {
    pub(crate) fn into_json(self) -> serde_json::Value {
        match self {
            SettingValue::String(text) => serde_json::Value::String(text),
            SettingValue::Bool(flag) => serde_json::Value::Bool(flag),
        }
    }
}
