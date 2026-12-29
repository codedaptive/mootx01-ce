use super::judge_refusal::judge_refusal;
use super::refused;
use crate::process_model_runtime::load_judge_package;
use fact_extraction_kit_providers::FactJudgePackage;
use model_runtime_kit::RuntimeFailure;
use std::path::Path;

pub(in crate::process_model_runtime) fn judge_package(selector: &Path, judge: Option<&Path>) -> Result<Option<FactJudgePackage>, RuntimeFailure> {
    let Some(judge) = judge else { return Ok(None) };
    load_judge_package(judge, selector)
        .map(|(package, _)| Some(package))
        .map_err(|refusal| {
            let (what, reason) = judge_refusal(refusal);
            refused(what, &reason)
        })
}
