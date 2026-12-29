// codechi:test rit
use model_runtime_kit::{ModelComputeUnit, RungFailure};
use model_runtime_kit_providers::rung_error_to_rung_failure;
use onnx_runtime_lib::{ComputeUnit, ListRefusal, ListRefusalClass, RungError};

#[test]
fn coreml_refusal_clears_its_cached_graph_through_the_real_clear() {
    let cache = std::env::temp_dir().join(format!("mrk-refusal-clear-{}", uuid::Uuid::new_v4()));
    let graph = cache.join("graphs/a.onnx");
    std::fs::create_dir_all(cache.join("1")).unwrap();
    std::fs::write(cache.join("1/model.txt"), graph.to_str().unwrap().as_bytes()).unwrap();

    let result = rung_error_to_rung_failure(
        ModelComputeUnit::NeuralEngine,
        RungError::Failed {
            unit: ComputeUnit::NeuralEngine,
            refusals: vec![ListRefusal {
                list: "coreml",
                class: ListRefusalClass::Other,
                error: "Failed to create MLModel while building the execution plan".to_string(),
            }],
        },
        Some(&cache),
        &graph,
    );
    let entry_kept = cache.join("1").exists();
    std::fs::remove_dir_all(&cache).unwrap();

    let (expected, expected_kept) = if cfg!(target_os = "macos") {
        (RungFailure::Refused("Failed to create MLModel while building the execution plan; the plan was discarded and 1 cache entries removed".to_string()), false)
    } else {
        (RungFailure::Failed("no neural-engine provider list opened the model: coreml: Failed to create MLModel while building the execution plan".to_string()), true)
    };
    assert_eq!(result, expected);
    assert_eq!(entry_kept, expected_kept);
}
