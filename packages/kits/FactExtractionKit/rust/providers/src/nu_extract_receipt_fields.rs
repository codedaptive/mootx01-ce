use std::path::Path;

use fact_extraction_kit::FactExtractionError;
use model_runtime_kit::export_receipt::{read_bytes, ModelPackageReceiptError, SCHEMA_VERSION};
use serde_json::Value;

/// The fields a NuExtract export receipt carries, read leniently: every field is
/// `None` when the bytes do not parse as strict JSON or `schema_version` is not
/// `export_receipt::SCHEMA_VERSION`. Swift twin: `NuExtractReceiptFields`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct NuExtractReceiptFields {
    /// The pinned weights identity, only when it is a valid weights id.
    pub weights_id: Option<String>,
    /// The graph's prefill width, only when a positive integer in range.
    pub prefill_tokens: Option<usize>,
    /// The peak bytes measured at export, only when a positive integer in range.
    pub measured_peak_bytes: Option<i64>,
}

impl NuExtractReceiptFields {
    /// The fields of the receipt `bytes`; all `None` when the bytes do not parse
    /// strictly or carry another schema version, and each field `None` on its own
    /// when it is absent or out of range.
    pub fn from_slice(bytes: &[u8]) -> Self {
        let root = model_runtime_kit::parse_first_wins_json(bytes);
        let Some(entries) = root.as_ref().and_then(Value::as_object)
            .filter(|entries| entries.get("schema_version").and_then(Value::as_u64) == Some(SCHEMA_VERSION))
        else {
            return Self::default();
        };
        let integer = |name: &str| entries.get(name).and_then(Value::as_u64)
            .and_then(|v| i64::try_from(v).ok()).filter(|v| *v > 0);
        Self {
            weights_id: entries.get("weights_id").and_then(Value::as_str)
                .filter(|text| model_runtime_kit::is_valid_weights_id(text)).map(String::from),
            prefill_tokens: integer("prefill_tokens").and_then(|v| usize::try_from(v).ok()),
            measured_peak_bytes: integer("measured_peak_bytes"),
        }
    }

    pub fn read(path: &Path) -> Result<Option<(Vec<u8>, Self)>, FactExtractionError> {
        match read_bytes(path) {
            Ok(bytes) => {
                let fields = Self::from_slice(&bytes);
                Ok(Some((bytes, fields)))
            }
            Err(ModelPackageReceiptError::Unavailable(_)) => Ok(None),
            Err(ModelPackageReceiptError::Invalid(message)) => {
                Err(FactExtractionError::InvalidRequest(format!("NuExtract {message}")))
            }
            Err(ModelPackageReceiptError::Tampered(message)) => {
                Err(FactExtractionError::InvalidRequest(format!("NuExtract receipt tampered: {message}")))
            }
        }
    }
}

#[cfg(test)]
#[path = "nu_extract_receipt_fields_tests.rs"]
mod tests;
