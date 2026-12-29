use std::path::Path;

use moot_product_identity::settings::SettingValue;
use serde_json::Value;

use super::{recall_key_outcomes, RecallKeyOutcome};

pub(crate) fn set_recall_compression(settings_dir: &Path, values: &[(String, SettingValue)]) -> Result<Vec<RecallKeyOutcome>, String> {
    let root: Option<Value> = std::fs::read(settings_dir.join("config.json")).ok().and_then(|bytes| serde_json::from_slice(&bytes).ok());
    let outcomes = recall_key_outcomes(root.as_ref(), values);
    let written: Vec<(String, SettingValue)> = outcomes.iter().filter_map(|outcome| match outcome {
        RecallKeyOutcome::Written { key, value } => Some((key.clone(), value.clone())),
        RecallKeyOutcome::Kept { .. } => None,
    }).collect();
    if !written.is_empty() {
        moot_product_identity::settings::write_values(settings_dir, "recall_compression", &written)?;
    }
    Ok(outcomes)
}
