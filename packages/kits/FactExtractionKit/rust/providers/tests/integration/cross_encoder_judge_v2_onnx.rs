use fact_extraction_kit::{FactExtractionError, FactJudgment, FactSourceAccess};
use fact_extraction_kit_providers::FactJudgePackage;
use model_runtime_kit::{ModelComputeUnit, ModelPlacements};
use crate::env_path::env_path;
use crate::judge_candidate::judge_candidate;
use crate::onnx_judge_fixture::{judge_package, judge_placement_lock, SELECTOR};

const SIGNATURE: &str = "cross-encoder judge model is not input_high, input_mid, input_low, attention_mask -> logits";

fn run_case(case: &str) {
    if env_path("ORT_DYLIB_PATH").is_none() {
        return;
    }
    let _held = judge_placement_lock();
    assert!(onnx_runtime_lib::initialize(None).is_ok());
    let dir = judge_package(case);
    let package = FactJudgePackage::load(dir.path(), SELECTOR).unwrap();
    let candidate = judge_candidate(r#"{"template":"{name} is a person", "fields":{"name":"Ada"}}"#);
    let score = || package.judge.judge(&candidate, "Ada is a person.", &FactSourceAccess::LOCAL_ONLY);
    match case {
        "valid" => {
            let confidence = match score() {
                Ok(FactJudgment::Local { confidence }) => confidence,
                other => panic!("{other:?}"),
            };
            assert!((confidence - 0.8437947344813395).abs() <= 1e-9, "{confidence}");
            let placements = ModelPlacements::shared().all();
            let placement = placements.iter().find(|p| p.model == "cross-encoder judge").unwrap();
            assert_eq!(placement.requested_unit, ModelComputeUnit::Cpu);
            assert_eq!(placement.unit, ModelComputeUnit::Cpu);
        }
        "dynamic_width" => {
            let result = score();
            assert!(matches!(&result, Err(FactExtractionError::InferenceFailed(reason)) if reason.starts_with("cross-encoder judge: ")), "{result:?}");
        }
        "missing_weights" => assert!(matches!(score(), Err(FactExtractionError::InvalidRequest(reason)) if reason.starts_with("cross-encoder judge: ") && reason != SIGNATURE)),
        _ => for _ in 0..2 {
            assert!(matches!(score(), Err(FactExtractionError::InvalidRequest(reason)) if reason == SIGNATURE), "{case}");
        },
    }
}

macro_rules! cases {
    ($($name:ident => $case:literal),+ $(,)?) => { $(
        #[test]
        fn $name() { run_case($case); }
    )+ };
}

cases! {
    valid_scores_and_records_cpu => "valid",
    refuses_input_shape => "input_shape",
    refuses_input_name => "input_name",
    refuses_input_type => "input_type",
    refuses_extra_output => "extra_output",
    refuses_output_name => "output_name",
    rejects_wrong_runtime_width => "dynamic_width",
    refuses_missing_weights => "missing_weights",
}
