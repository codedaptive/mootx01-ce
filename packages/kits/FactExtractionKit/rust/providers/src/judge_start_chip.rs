use fact_extraction_kit::FactExtractionError;
use model_runtime_kit::ModelComputeUnit;

pub(crate) fn check_judge_start_chip(manifest: &[u8]) -> Result<ModelComputeUnit, FactExtractionError> {
    let Ok(serde_json::Value::Object(fields)) = serde_json::from_slice(manifest) else {
        return Err(FactExtractionError::InvalidRequest("judge manifest is invalid".to_owned()));
    };
    match fields.get("start_chip").map(serde_json::Value::as_str) {
        None | Some(Some("neural_engine")) => Ok(ModelComputeUnit::NeuralEngine),
        Some(Some("gpu")) => Ok(ModelComputeUnit::Gpu),
        Some(Some("cpu")) => Ok(ModelComputeUnit::Cpu),
        Some(_) => Err(FactExtractionError::InvalidRequest(
            "judge manifest start_chip must be gpu, neural_engine or cpu".to_owned(),
        )),
    }
}

#[cfg(test)]
#[path = "judge_start_chip_tests.rs"]
mod tests;
