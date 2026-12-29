use crate::judge_vitisai::JudgeVitisai;
use fact_extraction_kit::FactExtractionError;
use serde_json::Value;

pub(crate) fn check_judge_vitisai(manifest: &[u8]) -> Result<Option<JudgeVitisai>, FactExtractionError> {
    let Ok(Value::Object(fields)) = serde_json::from_slice(manifest) else {
        return Err(FactExtractionError::InvalidRequest("judge manifest is invalid".to_owned()));
    };
    let Some(block) = fields.get("vitisai") else { return Ok(None) };
    let vitisai = vitisai(block).ok_or_else(|| FactExtractionError::InvalidRequest(
        "judge manifest vitisai must be experiment_features and provider_options".to_owned(),
    ))?;
    if vitisai.provider_options.contains_key("config_file") {
        return Err(FactExtractionError::InvalidRequest(
            "judge manifest vitisai provider_options must not carry config_file".to_owned(),
        ));
    }
    Ok(Some(vitisai))
}

fn vitisai(block: &Value) -> Option<JudgeVitisai> {
    let fields = block.as_object().filter(|fields| fields.len() == 2)?;
    let experiment_features = fields.get("experiment_features")?.as_array()?.iter()
        .map(|feature| feature.as_str().filter(|feature| !feature.is_empty()).map(str::to_owned))
        .collect::<Option<_>>()?;
    let provider_options = fields.get("provider_options")?.as_object()?.iter()
        .map(|(key, value)| value.as_str().map(|value| (key.clone(), value.to_owned())))
        .collect::<Option<_>>()?;
    Some(JudgeVitisai { experiment_features, provider_options })
}

#[cfg(test)]
#[path = "check_judge_vitisai_tests.rs"]
mod tests;
