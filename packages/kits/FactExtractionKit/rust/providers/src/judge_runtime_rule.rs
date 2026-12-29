use crate::fact_judge_package::{JUDGE_RUNTIME_CANDLE, JUDGE_RUNTIME_COREAI, JUDGE_RUNTIME_ONNX};
use fact_extraction_kit::FactExtractionError;

pub(crate) fn check_judge_runtime(runtime: Option<&str>) -> Result<(), FactExtractionError> {
    let here = JUDGE_RUNTIME_ONNX;
    let reason = match runtime {
        Some(runtime) if runtime == here => return Ok(()),
        Some(runtime @ (JUDGE_RUNTIME_CANDLE | JUDGE_RUNTIME_COREAI)) => {
            format!("judge package is for the {runtime} runtime; this port runs {here}")
        }
        Some(_) => "unsupported judge runtime".to_owned(),
        None => "judge package names no runtime".to_owned(),
    };
    Err(FactExtractionError::InvalidRequest(reason))
}

#[cfg(test)]
#[path = "judge_runtime_rule_tests.rs"]
mod tests;
