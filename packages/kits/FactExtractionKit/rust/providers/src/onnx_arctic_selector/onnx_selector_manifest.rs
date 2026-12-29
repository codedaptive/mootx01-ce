use crate::arctic_selector::StandaloneHeader;
use crate::ArcticMemberOutput;
use serde::Deserialize;
use std::path::Path;

#[derive(Deserialize)]
pub(super) struct OnnxSelectorManifest {
    #[serde(flatten)]
    pub(super) header: StandaloneHeader,
    pub(super) output: ArcticMemberOutput,
    pub(super) sequence_lengths: Vec<usize>,
}

impl OnnxSelectorManifest {
    pub(super) fn read(directory: &Path) -> Result<Self, String> {
        Self::parse(&std::fs::read(directory.join("selector_manifest.json")).map_err(|e| e.to_string())?)
    }

    fn parse(bytes: &[u8]) -> Result<Self, String> {
        let manifest: Self = serde_json::from_slice(bytes).map_err(|e| e.to_string())?;
        if manifest.sequence_lengths != [512] {
            return Err("selector sequence lengths must be [512]".into());
        }
        Ok(manifest)
    }
}

#[cfg(test)]
#[path = "onnx_selector_manifest_tests.rs"]
mod tests;
