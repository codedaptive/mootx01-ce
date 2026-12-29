use std::path::{Path, PathBuf};

use fact_extraction_kit::FactExtractionError;
use model_runtime_kit::export_receipt::{FILE_NAME, SCHEMA_VERSION};
use serde_json::Value;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NuExtractExportReceipt {
    pub weights_id: Option<String>,
    pub prefill_tokens: usize,
    pub measured_peak_bytes: i64,
}

impl NuExtractExportReceipt {
    pub fn path_in(directory: &Path) -> PathBuf {
        directory.join(FILE_NAME)
    }

    pub fn from_slice(bytes: &[u8]) -> Result<Self, FactExtractionError> {
        let invalid = |reason: &str| FactExtractionError::InvalidRequest(format!("NuExtract export receipt {reason}"));
        let root = model_runtime_kit::parse_first_wins_json(bytes);
        let entries = root.as_ref().and_then(Value::as_object).ok_or_else(|| invalid("does not parse"))?;
        let integer = |name: &str| entries.get(name).and_then(Value::as_u64);
        if integer("schema_version") != Some(SCHEMA_VERSION) {
            return Err(invalid("schema is unsupported"));
        }
        let weights_id = match entries.get("weights_id") {
            None | Some(Value::Null) => None,
            Some(Value::String(text)) if model_runtime_kit::is_valid_weights_id(text) => Some(text.clone()),
            Some(_) => return Err(invalid("holds an invalid weights_id")),
        };
        let prefill_tokens = integer("prefill_tokens").and_then(|v| usize::try_from(v).ok()).filter(|v| *v > 0);
        let measured_peak_bytes = integer("measured_peak_bytes").and_then(|v| i64::try_from(v).ok()).filter(|v| *v > 0);
        match (prefill_tokens, measured_peak_bytes) {
            (Some(prefill_tokens), Some(measured_peak_bytes)) =>
                Ok(Self { weights_id, prefill_tokens, measured_peak_bytes }),
            _ => Err(invalid("holds an empty or nonpositive value")),
        }
    }
}

#[cfg(test)]
#[path = "nu_extract_export_receipt_tests.rs"]
mod tests;
