//! `NativeFactPackage`: a native fact package's engine, read from the manifest file the caller names.
use std::path::Path;
use fact_extraction_kit::FactExtractionError;
use super::NativeTinyFactPackage;

#[derive(Debug)]
pub enum NativeFactPackage {
    Tiny(NativeTinyFactPackage),
}

impl NativeFactPackage {
    pub fn load(path: &Path) -> Result<Self, FactExtractionError> {
        let bytes = std::fs::read(path)
            .map_err(|e| FactExtractionError::Unavailable(e.to_string()))?;
        let value: serde_json::Value = serde_json::from_slice(&bytes)
            .map_err(|e| FactExtractionError::InvalidRequest(e.to_string()))?;
        match value.get("engine") {
            None | Some(serde_json::Value::String(_)) if value.get("engine").is_none()
                || value.get("engine").and_then(|v| v.as_str()) == Some("tiny") => {
                let package: NativeTinyFactPackage = serde_json::from_value(value)
                    .map_err(|e| FactExtractionError::InvalidRequest(e.to_string()))?;
                package.validate()?;
                Ok(Self::Tiny(package))
            }
            _ => Err(FactExtractionError::InvalidRequest(
                "unsupported native fact package engine".into())),
        }
    }
}
