use moot_product_identity::settings::SettingValue;
use serde_json::Value;

use super::RecallKeyOutcome;
use crate::commands::names_recall_key;

pub(crate) fn recall_key_outcomes(root: Option<&Value>, values: &[(String, SettingValue)]) -> Vec<RecallKeyOutcome> {
    values.iter().map(|(key, value)| {
        let kept = root.is_some_and(|root| match key.as_str() {
            "enabled" => root.get("recall_compression").and_then(Value::as_object).is_some_and(|recall| recall.contains_key(key)),
            _ => names_recall_key(root, key),
        });
        if kept {
            RecallKeyOutcome::Kept { key: key.clone() }
        } else {
            RecallKeyOutcome::Written { key: key.clone(), value: value.clone() }
        }
    }).collect()
}
