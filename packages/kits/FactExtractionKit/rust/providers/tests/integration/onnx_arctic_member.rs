use fact_extraction_kit_providers::test_support::OnnxSelectorFolder;
use fact_extraction_kit_providers::OnnxArcticMember;
use model_runtime_kit::RuntimeFailure;
use serde_json::json;

#[test]
fn member_session_slot() {
    if onnx_runtime_lib::initialize(None).is_err() {
        println!("skip member_session_slot: ONNX Runtime unavailable");
        return;
    }
    let mut failures = Vec::new();
    for case in ["scores", "reload works", "reload refused"] {
        let result = std::panic::catch_unwind(|| {
            let dir = tempfile::tempdir().unwrap();
            OnnxSelectorFolder::default().write(dir.path());
            std::fs::remove_file(dir.path().join("selector_manifest.json")).unwrap();
            let manifest = json!({
                "schema_version": 1,
                "architecture": "arctic-finder-member-v1",
                "head_hidden_size": 1,
                "temperature": 1.0,
                "sequence_lengths": [512],
                "heads": {"categories": {"kind": "multilabel", "labels": ["age", "birthday"]}},
                "inputs": [
                    {"name": "input_high", "dtype": "Float16"},
                    {"name": "input_mid", "dtype": "Float16"},
                    {"name": "input_low", "dtype": "Float16"},
                    {"name": "attention_mask", "dtype": "Float16"}
                ],
                "id_split": {"base": 64, "inputs": ["input_high", "input_mid", "input_low"], "dtype": "Float16"},
                "output": {"name": "logits", "width": 7, "heads": [
                    {"name": "categories", "width": 2, "columns": [0, 2]}
                ]}
            });
            std::fs::write(dir.path().join("member_manifest.json"), serde_json::to_vec(&manifest).unwrap()).unwrap();
            let member = OnnxArcticMember::load(dir.path()).unwrap();
            if case != "scores" {
                member.unload();
            }
            if case == "reload refused" {
                std::fs::remove_file(dir.path().join("model.onnx")).unwrap();
                assert_eq!(member.score_heads("hello world"), Err(RuntimeFailure::AssetMismatch));
            } else {
                let scores = member.score_heads("hello world").unwrap();
                assert_eq!(scores.len(), 1);
                assert_eq!(scores["categories"].len(), 2);
                for (label, expected) in [("age", 0.7310585786), ("birthday", 0.8807970780)] {
                    assert!((scores["categories"][label] - expected).abs() < 0.001, "{case}/{label}: {}", scores["categories"][label]);
                }
            }
        });
        if result.is_err() { failures.push(case); } else { println!("passed row: {case}"); }
    }
    assert!(failures.is_empty(), "failed rows: {failures:?}");
}
