use super::onnx_arctic_member_parts::onnx_arctic_member_parts;
use super::OnnxArcticMember;
use crate::onnx_graph::ArcticOnnxSlot;
use model_runtime_kit::{ModelComputeUnit, RuntimeFailure};
use std::path::Path;

impl OnnxArcticMember {
    pub fn load(directory: &Path) -> Result<Self, RuntimeFailure> {
        let parts = onnx_arctic_member_parts(directory).map_err(|_| RuntimeFailure::AssetMismatch)?;
        let session =
            ArcticOnnxSlot::open(directory, "arctic finder member", ModelComputeUnit::NeuralEngine, parts.output, None)?;
        Ok(Self {
            labels: parts.labels,
            temperature: parts.temperature,
            columns: parts.columns,
            length: parts.length,
            tokenizer: parts.tokenizer,
            session,
        })
    }

    pub fn labels(&self) -> &[String] {
        &self.labels
    }

    pub fn input_ids(&self, text: &str) -> Result<Vec<u32>, RuntimeFailure> {
        self.tokenizer.ids(text)
    }

    pub fn unload(&self) {
        self.session.unload();
    }
}

#[cfg(test)]
#[path = "onnx_arctic_member_impl_tests.rs"]
mod tests;
