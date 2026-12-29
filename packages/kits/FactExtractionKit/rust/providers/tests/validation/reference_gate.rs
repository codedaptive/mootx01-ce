use crate::judge_candidate::judge_candidate;
use fact_extraction_kit::{FactExtractionError, FactJudgment, FactSourceAccess};
use model_runtime_kit::{ModelComputeUnit, ModelPlacements};
use fact_extraction_kit_providers::FactJudgePackage;
use serde::Deserialize;
use std::path::Path;

#[derive(Deserialize)]
struct Case {
    row_id: String,
    text: String,
    claim: String,
    #[serde(default)]
    over_limit: bool,
    p_true: Option<f64>,
}
#[derive(Deserialize)]
struct Vectors { cases: Vec<Case>, extra_cases: Vec<Case> }

pub fn reference_gate(package_name: &str, lab_dir: &Path, package: &FactJudgePackage) -> ModelComputeUnit {
    let bytes = std::fs::read(lab_dir.join("reference_vectors.json")).expect("reference_vectors.json is unreadable");
    let vectors: Vectors = serde_json::from_slice(&bytes).expect("reference_vectors.json is invalid");
    let mut unit = None;
    for case in vectors.cases.iter().chain(&vectors.extra_cases) {
        let result = package.judge.judge(&judge_candidate(&case.claim), &case.text, &FactSourceAccess::LOCAL_ONLY);
        if let Some(p_true) = case.p_true {
            let confidence = match result {
                Ok(FactJudgment::Local { confidence }) => confidence,
                other => panic!("{package_name} gate: {}: {other:?}", case.row_id),
            };
            assert!((confidence - p_true).abs() <= 0.01, "{package_name} gate: {}: P(true) {confidence} is more than 0.01 from {p_true}", case.row_id);
            unit = unit.or_else(|| Some(judge_unit(package_name)));
        } else if case.over_limit {
            match result {
                Err(FactExtractionError::InferenceFailed(reason))
                    if reason.starts_with("cross-encoder judge: claim is ")
                        && reason.ends_with(" tokens with the pair's specials, leaving no premise token in the package's max_tokens 512") => {}
                other => panic!("{package_name} gate: {}: over-limit claim not refused for its length: {other:?}", case.row_id),
            }
        } else {
            panic!("{package_name} gate: {}: case has neither p_true nor over_limit", case.row_id);
        }
    }
    unit.unwrap_or_else(|| panic!("{package_name} gate: no case was scored"))
}

fn judge_unit(package_name: &str) -> ModelComputeUnit {
    ModelPlacements::shared().all().into_iter()
        .find(|placement| placement.model == "cross-encoder judge")
        .unwrap_or_else(|| panic!("{package_name} gate: no cross-encoder judge placement after the first score"))
        .unit
}
