use std::ffi::OsString;
use std::path::{Path, PathBuf};

use fact_extraction_kit::{FactExtractionError, FactExtractorKind, FactExtractorModelSpec};

use crate::nuextract_onnx_worker_provider_id::NUEXTRACT_ONNX_WORKER_PROVIDER_ID;
use crate::OnnxTinyPackage;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NuExtractWorkerConfig {
    pub onnx_asset: PathBuf,
    pub tokenizer_path: PathBuf,
    pub model_id: String,
    pub model_version: String,
    pub schema_version: String,
    pub maximum_input_characters: usize,
    pub maximum_facts_per_source: usize,
    pub maximum_new_tokens: usize,
    pub prefill_tokens: usize,
    pub preferred_unit: fact_extraction_kit::FactComputeUnit,
}

impl NuExtractWorkerConfig {
    pub fn tiny_v1_5(
        onnx_asset: impl Into<PathBuf>,
        tokenizer_path: impl Into<PathBuf>,
        model_version: impl Into<String>,
        prefill_tokens: usize,
    ) -> Self {
        Self {
            onnx_asset: onnx_asset.into(),
            tokenizer_path: tokenizer_path.into(),
            model_id: "numind/NuExtract-1.5-tiny".into(),
            model_version: model_version.into(),
            schema_version: "kgfact-extraction-v1".into(),
            maximum_input_characters: 12_000,
            maximum_facts_per_source: 16,
            maximum_new_tokens: 1_024,
            prefill_tokens,
            preferred_unit: fact_extraction_kit::FactComputeUnit::Gpu,
        }
    }

    pub fn worker_arguments(&self) -> Vec<OsString> {
        let mut arguments: Vec<OsString> = Vec::new();
        let mut flag = |name: &str, value: OsString| { arguments.push(name.into()); arguments.push(value); };
        flag("--onnx-asset", self.onnx_asset.clone().into_os_string());
        flag("--tokenizer", self.tokenizer_path.clone().into_os_string());
        flag("--model-id", self.model_id.clone().into());
        flag("--model-version", self.model_version.clone().into());
        flag("--schema-version", self.schema_version.clone().into());
        flag("--maximum-input-characters", self.maximum_input_characters.to_string().into());
        flag("--maximum-facts", self.maximum_facts_per_source.to_string().into());
        flag("--maximum-new-tokens", self.maximum_new_tokens.to_string().into());
        flag("--prefill-tokens", self.prefill_tokens.to_string().into());
        flag("--extractor-unit", self.preferred_unit.as_str().into());
        arguments
    }

    pub(crate) fn spec(&self) -> FactExtractorModelSpec {
        FactExtractorModelSpec { provider_id: NUEXTRACT_ONNX_WORKER_PROVIDER_ID.into(), model_id: self.model_id.clone(),
            model_version: self.model_version.clone(), schema_version: self.schema_version.clone(),
            extractor_kind: FactExtractorKind::SpecializedModel, maximum_input_characters: self.maximum_input_characters,
            maximum_facts_per_source: self.maximum_facts_per_source }
    }

    pub(crate) fn onnx_files(&self) -> impl Iterator<Item = PathBuf> + '_ {
        OnnxTinyPackage::graph_file_names().iter().map(|name| self.onnx_asset.join(name))
    }

    pub(crate) fn validate_engine(&self) -> Result<(), FactExtractionError> {
        directory("ONNX package", &self.onnx_asset)?;
        for file in self.onnx_files() {
            regular_file("ONNX file", &file)?;
        }
        regular_file("tokenizer", &self.tokenizer_path)?;
        if self.model_id.is_empty()
            || self.model_version.is_empty()
            || self.schema_version.is_empty()
            || self.maximum_input_characters == 0
            || self.maximum_facts_per_source == 0
            || self.maximum_new_tokens == 0
            || self.prefill_tokens == 0
        {
            return Err(FactExtractionError::InvalidRequest(
                "NuExtract worker configuration contains an empty identity or zero bound".into(),
            ));
        }
        Ok(())
    }
}

fn metadata(label: &str, path: &Path) -> Result<std::fs::Metadata, FactExtractionError> {
    std::fs::metadata(path).map_err(|error| {
        FactExtractionError::Unavailable(format!("{label} {} is unavailable: {error}", path.display()))
    })
}

fn directory(label: &str, path: &Path) -> Result<(), FactExtractionError> {
    if !metadata(label, path)?.is_dir() {
        return Err(FactExtractionError::Unavailable(format!("{label} {} is not a directory", path.display())));
    }
    Ok(())
}

fn regular_file(label: &str, path: &Path) -> Result<(), FactExtractionError> {
    if !metadata(label, path)?.is_file() {
        return Err(FactExtractionError::Unavailable(format!("{label} {} is not a regular file", path.display())));
    }
    Ok(())
}

#[cfg(test)]
#[path = "nuextract_config_tests.rs"]
mod tests;
