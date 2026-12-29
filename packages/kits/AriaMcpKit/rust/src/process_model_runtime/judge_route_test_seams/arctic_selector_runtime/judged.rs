//! `judged`: `arctic_selector_runtime::judged`, which is `pub(super)`, for the
//! judge route test. Dev-only, not product API.

use fact_extraction_kit_providers::{FactJudgePackage, JevJudgeSetup, SelectedTinyFactExtractor};
use model_runtime_kit::RuntimeFailure;

pub fn judged(extractor: SelectedTinyFactExtractor, judge: Option<FactJudgePackage>, owner_id: &str,
    jev: Option<JevJudgeSetup>) -> Result<SelectedTinyFactExtractor, RuntimeFailure> {
    crate::process_model_runtime::arctic_selector_runtime::judged(extractor, judge, owner_id, jev)
}
