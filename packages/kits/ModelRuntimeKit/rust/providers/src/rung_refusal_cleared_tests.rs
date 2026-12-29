// codechi:test zut
use crate::rung_refusal_cleared::rung_refusal_cleared;
use model_runtime_kit::{ModelComputeUnit, RungFailure};
use onnx_runtime_lib::{ComputeUnit, ListRefusal, ListRefusalClass, RungError};
use std::cell::RefCell;
use std::path::{Path, PathBuf};

#[test]
fn a_rung_error_becomes_its_failure_with_the_refusal_cleared() {
    for (name, on_macos, expected, expected_calls) in [
        ("on macos the contention is refused and cleared", true,
         RungFailure::Refused("Failed to create MLModel while building the execution plan; the plan was discarded and 1 cache entries removed".to_string()),
         vec![(PathBuf::from("/cache"), PathBuf::from("/graphs/a.onnx"))]),
        ("off macos the contention fails and nothing is cleared", false,
         RungFailure::Failed("no neural-engine provider list opened the model: coreml: Failed to create MLModel while building the execution plan".to_string()),
         vec![]),
    ] {
        let error = RungError::Failed { unit: ComputeUnit::NeuralEngine, refusals: vec![ListRefusal {
            list: "coreml", class: ListRefusalClass::Other,
            error: "Failed to create MLModel while building the execution plan".to_string() }] };
        let calls = RefCell::new(Vec::new());
        let result = rung_refusal_cleared(ModelComputeUnit::NeuralEngine, error, on_macos, Some(Path::new("/cache")),
            Path::new("/graphs/a.onnx"), |cache: &Path, graph: &Path| {
                calls.borrow_mut().push((cache.to_path_buf(), graph.to_path_buf()));
                Ok(1)
            });
        assert_eq!(result, expected, "{name}");
        assert_eq!(calls.into_inner(), expected_calls, "{name}");
    }
}
