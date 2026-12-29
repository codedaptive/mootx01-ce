use moot_product_identity::settings::SettingValue;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum RecallKeyOutcome {
    Written { key: String, value: SettingValue },
    Kept { key: String },
}

impl RecallKeyOutcome {
    pub(crate) fn line(&self) -> String {
        match self {
            RecallKeyOutcome::Written { key, value } => {
                let text = match value {
                    SettingValue::String(text) => text.as_str(),
                    SettingValue::Bool(true) => "true",
                    SettingValue::Bool(false) => "false",
                };
                format!("recall_compression.{key} set to {text}")
            }
            RecallKeyOutcome::Kept { key } => format!("recall_compression.{key} already set; left as is"),
        }
    }
}
