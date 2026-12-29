//! `judge_package`: `arctic_selector_runtime::judge_package`, which is
//! `pub(super)`, for the judge route test. Dev-only, not product API.

use fact_extraction_kit_providers::FactJudgePackage;
use model_runtime_kit::RuntimeFailure;
use std::path::Path;

pub fn judge_package(selector: &Path, judge: Option<&Path>) -> Result<Option<FactJudgePackage>, RuntimeFailure> {
    crate::process_model_runtime::arctic_selector_runtime::judge_package(selector, judge)
}
