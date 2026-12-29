use super::manifest::Manifest;
use super::support::invalid;
use super::JUDGE_RUNTIME_ONNX;
use crate::cross_encoder_v2_head::CrossEncoderV2Head;
use fact_extraction_kit::FactExtractionError;
use serde_json::Value;
use std::collections::BTreeMap;

fn integer(value: &Value) -> Option<usize> {
    value.as_i64().and_then(|n| usize::try_from(n).ok())
}

fn field(value: &Option<Value>) -> Option<usize> {
    value.as_ref().and_then(integer)
}

fn rungs(value: &Option<Value>, max_tokens: usize) -> Option<Vec<usize>> {
    let rungs = value.as_ref()?.as_array()?.iter().map(integer).collect::<Option<Vec<usize>>>()?;
    let ascending = rungs.windows(2).all(|pair| pair[0] < pair[1]);
    (*rungs.first()? >= 1 && ascending && rungs.last() == Some(&max_tokens)).then_some(rungs)
}

pub(super) fn cross_encoder_v2_head(
    manifest: &Manifest,
    max_tokens: usize,
    files: &BTreeMap<String, String>,
) -> Result<CrossEncoderV2Head, FactExtractionError> {
    let scores_columns = field(&manifest.scores_columns)
        .filter(|&n| n >= 1)
        .ok_or_else(|| invalid("judge manifest scores_columns must be a positive integer"))?;
    let labels = field(&manifest.labels)
        .filter(|n| (1..=scores_columns).contains(n))
        .ok_or_else(|| invalid("judge manifest labels must be an integer from 1 to scores_columns"))?;
    let support_index = field(&manifest.support_index)
        .filter(|&n| n < labels)
        .ok_or_else(|| invalid("judge manifest support_index must be an integer below labels"))?;
    let rungs = rungs(&manifest.rungs, max_tokens)
        .ok_or_else(|| invalid("judge manifest rungs must be ascending positive integers ending at max_tokens"))?;
    if manifest.runtime.as_deref() == Some(JUDGE_RUNTIME_ONNX) && rungs != [max_tokens] {
        return Err(invalid("judge manifest rungs must be [max_tokens] on onnx"));
    }
    let model_pin = files.get("model").and_then(|path| manifest.files_sha256.get(path));
    match (&manifest.asset_sha256, model_pin) {
        (Some(Value::String(declared)), Some(pin)) if declared == pin => {
            Ok(CrossEncoderV2Head { scores_columns, labels, support_index })
        }
        _ => Err(invalid("judge manifest asset_sha256 does not match the model asset")),
    }
}
