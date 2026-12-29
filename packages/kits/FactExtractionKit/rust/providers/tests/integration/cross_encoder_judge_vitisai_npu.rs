use fact_extraction_kit::FactSourceAccess;
use fact_extraction_kit_providers::FactJudgePackage;
use model_runtime_kit::{ModelComputeUnit, ModelPlacements};

use crate::env_path::env_path;
use crate::judge_candidate::judge_candidate;
use crate::onnx_judge_fixture::judge_placement_lock;

#[test]
fn v23_vitisai_partition_barrier_judges_on_npu() {
    let Some(folder) = env_path("MOOT_CROSS_ENCODER_JUDGE_V23_VITISAI") else { return };
    let manifest: serde_json::Value = serde_json::from_slice(
        &std::fs::read(folder.join("judge_manifest.json")).unwrap(),
    ).unwrap();
    assert_eq!(manifest["vitisai"], serde_json::json!({
        "experiment_features": ["PartitionBarrier"],
        "provider_options": {"graph_split_export_tensor_names": "/LayerNormalization_24_output_0"}
    }));
    let _held = judge_placement_lock();
    let package = FactJudgePackage::load(&folder, manifest["template_sha256"].as_str().unwrap()).unwrap();
    let candidate = judge_candidate(r#"{"fields":{"action":"3,144,400","when":"1872"},"template":"rule_policy"}"#);
    assert!(package.judge.judge(&candidate, "In 1872 the Russian Empire was blacklisted for cattle plague.", &FactSourceAccess::LOCAL_ONLY).is_ok());
    let placements = ModelPlacements::shared().all();
    let placement = placements.iter().find(|p| p.model == "cross-encoder judge").expect("judge placement");
    assert_eq!(placement.requested_unit, ModelComputeUnit::NeuralEngine);
    assert_eq!(placement.unit, ModelComputeUnit::NeuralEngine);
    assert_eq!(placement.fallback_reason, None);
}
