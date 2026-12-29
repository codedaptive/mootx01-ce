use std::path::{Path, PathBuf};
use crate::parse_first_wins_json;
use super::{read_bytes, receipt_name_beside, ModelPackageReceipt, ModelPackageReceiptError, FILE_NAME, SCHEMA_VERSION};

impl ModelPackageReceipt {
    /// The receipt location for a package or member directory.
    pub fn path_in(directory: &Path) -> PathBuf {
        directory.join(FILE_NAME)
    }

    pub fn path_beside(asset: &Path) -> Option<PathBuf> {
        let dotted = asset.as_os_str().as_encoded_bytes()
            .split(|byte| std::path::is_separator(char::from(*byte)))
            .any(|segment| segment == b"." || segment == b"..");
        if !asset.is_absolute() || dotted {
            return None;
        }
        Some(asset.with_file_name(receipt_name_beside(asset.file_name()?)))
    }

    /// Read and validate the receipt in `directory`.
    pub fn in_directory(directory: &Path) -> Result<Self, ModelPackageReceiptError> {
        Self::from_slice(&read_bytes(&Self::path_in(directory))?)
    }

    /// Parse and validate receipt bytes: a JSON object whose repeated key keeps
    /// its first value; `as_u64` is `None` for a float token (`1024.0`, `1e3`),
    /// a negative or a non-number.
    pub fn from_slice(bytes: &[u8]) -> Result<Self, ModelPackageReceiptError> {
        let invalid = |reason: &str| ModelPackageReceiptError::Invalid(format!("model package receipt {reason}"));
        let root = parse_first_wins_json(bytes);
        let entries = root.as_ref().and_then(|value| value.as_object()).ok_or_else(|| invalid("does not parse"))?;
        let integer = |name: &str| entries.get(name).and_then(|value| value.as_u64());
        if integer("schema_version") != Some(SCHEMA_VERSION) {
            return Err(invalid("schema is unsupported"));
        }
        match integer("measured_peak_bytes").and_then(|v| i64::try_from(v).ok()).filter(|v| *v > 0) {
            Some(measured_peak_bytes) => Ok(Self { measured_peak_bytes }),
            None => Err(invalid("holds an empty or nonpositive value")),
        }
    }
}
