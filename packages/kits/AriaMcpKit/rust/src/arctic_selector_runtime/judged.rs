//! `judged`: a selected extractor with its judge stage attached.
use super::refused;
use fact_extraction_kit_providers::{FactJudgePackage, SelectedTinyFactExtractor};
use model_runtime_kit::RuntimeFailure;
use model_runtime_kit::protocol::runtime_failure_name;
use std::sync::Arc;

pub(in crate::process_model_runtime) fn judged(extractor: SelectedTinyFactExtractor, judge: Option<FactJudgePackage>, owner_id: &str,
    jev: Option<fact_extraction_kit_providers::JevJudgeSetup>)
    -> Result<SelectedTinyFactExtractor, RuntimeFailure> {
    let extractor = local_judged(extractor, judge, owner_id)?;
    Ok(match jev {
        Some(jev) => {
            let local = extractor.judge();
            extractor.replacing_judge(Arc::new(fact_extraction_kit_providers::JevFactJudge::new(
                local, jev.key_source, jev.transport, jev.failure_log, jev.clock)))
        }
        None => extractor,
    })
}

/// `extractor` with the local judge stage when `judge` is set.
fn local_judged(extractor: SelectedTinyFactExtractor, judge: Option<FactJudgePackage>, owner_id: &str)
    -> Result<SelectedTinyFactExtractor, RuntimeFailure> {
    let Some(judge) = judge else { return Ok(extractor) };
    let default_cut = judge.defaults.cut;
    let descriptor = fact_extraction_kit_providers::fact_judge_runtime::descriptor(&judge)
        .and_then(|descriptor| super::super::require_fits_budget(&descriptor).map(|_| descriptor))
        .map_err(|failure| refused("judge package", runtime_failure_name(&failure)))?;
    super::super::JUDGE_BACKENDS.register(judge, &descriptor.package_id);
    Ok(extractor.with_judge(Arc::new(fact_extraction_kit_providers::fact_judge_runtime::RuntimeFactJudge::new(
        descriptor, super::super::manager(), format!("{owner_id}:judge"))), default_cut))
}
