use std::path::Path;
use fact_extraction_kit::FactExtractionError;

use crate::OnnxTinyPackage;

#[derive(Debug, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NativeTinyFactPackage {
    pub version: u32,
    pub mode: String,
    pub extractor_revision: String,
    pub extractor_asset: String,
    pub extractor_tokenizer: String,
}

impl NativeTinyFactPackage {
    pub const REVISION: &'static str = "63e2e80c804d9c97f3f19a4aa25613e7beca83c9";

    pub fn validate(&self) -> Result<(), FactExtractionError> {
        if self.version != 1 || self.mode != "all" || self.extractor_revision != Self::REVISION {
            return Err(FactExtractionError::InvalidRequest(
                "unsupported Tiny native package identity, mode, or format".into()));
        }
        let asset = Path::new(&self.extractor_asset);
        let tokenizer = Path::new(&self.extractor_tokenizer);
        let graphs_present = asset.is_absolute() && asset.is_dir() && OnnxTinyPackage::graph_file_names().iter()
            .all(|name| asset.join(name).is_file());
        if !graphs_present || !tokenizer.is_absolute() || !tokenizer.is_file() {
            return Err(FactExtractionError::Unavailable("Tiny native asset is unavailable".into()));
        }
        Ok(())
    }
}
