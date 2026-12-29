use super::onnx_arctic_selector_parts::onnx_arctic_selector_parts;
use super::selector_parts_error::SelectorPartsError;
use super::{check_selector_source_window, OnnxArcticSelector};
use crate::onnx_graph::ArcticOnnxSlot;
use fact_extraction_kit::FactExtractionError;
use model_runtime_kit::{ModelComputeUnit, RuntimeFailure};
use std::path::Path;

impl OnnxArcticSelector {
    pub fn load(directory: &Path, expected_template_sha256: &str) -> Result<Self, RuntimeFailure> {
        // A model-file failure keeps its own code (a non-regular receipt is UnsupportedPackage); every other
        // package check that fails is AssetMismatch.
        let parts = onnx_arctic_selector_parts(directory, expected_template_sha256).map_err(|error| match error {
            SelectorPartsError::Failure(failure) => failure,
            SelectorPartsError::Invalid(_) => RuntimeFailure::AssetMismatch,
        })?;
        let width = parts.columns.last().map_or(0, |(_, range)| range.end);
        let session = ArcticOnnxSlot::open(directory, "arctic selector", ModelComputeUnit::Gpu, parts.output, Some(width))?;
        let mut heads = parts.header.heads;
        Ok(Self {
            threshold: parts.header.threshold,
            top_k: parts.header.top_k,
            width,
            heads: parts.columns.into_iter().filter_map(|(name, range)| heads.remove(&name).map(|head| (name, range, head))).collect(),
            tokenizer: parts.tokenizer,
            session,
        })
    }

    pub fn unload(&self) {
        self.session.unload();
    }

    pub fn input_ids(&self, text: &str) -> Result<Vec<u32>, RuntimeFailure> {
        self.tokenizer.ids(text)
    }

    pub fn check_source_window(&self, text: &str) -> Result<(), FactExtractionError> {
        check_selector_source_window(&self.tokenizer, text)
    }
}

#[cfg(test)]
#[path = "onnx_arctic_selector_load_tests.rs"]
mod tests;
