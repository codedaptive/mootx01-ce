use super::model_files::model_judge;
use super::verified_before_load::verified_before_load;
use super::verify_files::verify_files;
use super::StubFactJudge;
use crate::cross_encoder_v2_head::CrossEncoderV2Head;
use crate::judge_vitisai::JudgeVitisai;
use fact_extraction_kit::{FactExtractionError, FactJudge};
use model_runtime_kit::{ModelComputeUnit, WalkFailure};
use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::Arc;

#[derive(Clone, Debug)]
pub struct FactJudgeLoader {
    pub(super) directory: PathBuf,
    pub(super) architecture: String,
    pub(super) files: Option<BTreeMap<String, String>>,
    pub(super) max_tokens: Option<usize>,
    pub(super) files_sha256: BTreeMap<String, String>,
    pub(super) stub_table: Option<Vec<u8>>,
    pub(super) cross_encoder_v2: Option<CrossEncoderV2Head>,
    pub(super) start: ModelComputeUnit,
    pub(super) vitisai: Option<JudgeVitisai>,
}

impl FactJudgeLoader {
    pub fn load(&self) -> Result<Arc<dyn FactJudge>, WalkFailure<FactExtractionError>> {
        match &self.files {
            None => Ok(Arc::new(StubFactJudge::new(self.stub_table.as_deref().unwrap_or_default()).map_err(WalkFailure::Failed)?)),
            Some(files) => verified_before_load(
                || verify_files(&self.directory, &self.files_sha256),
                || model_judge(&self.directory, &self.architecture, files, &self.files_sha256, self.max_tokens.expect("set with files"), self.cross_encoder_v2,
                    self.start, self.vitisai.clone()),
            ),
        }
    }
}
