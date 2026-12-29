// codechi:test rit
use model_runtime_kit::protocol::{MootAIPayload, WorkerRequest};
use model_runtime_kit::{ModelHost, ModelHostLoaders, ModelLoadState, ModelLoadStatus};

use super::tiny_extraction_operation;

#[test]
fn tiny_extraction_operation_answers_its_engine_or_its_load_failure() {
    let empty_package = tempfile::tempdir().unwrap();
    let package = empty_package.path().display().to_string();
    let tokenizer = format!("{package}/tokenizer.json");
    let named = ["--onnx-asset", package.as_str(), "--tokenizer", tokenizer.as_str(), "--model-id", "m",
        "--model-version", "v", "--schema-version", "s", "--maximum-input-characters", "1", "--maximum-facts", "1",
        "--maximum-new-tokens", "1", "--prefill-tokens", "8"].map(String::from).to_vec();
    let rows = [
        ("no arguments", vec![], "mootai hosts no NuExtract engine", "not hosted by this process"),
        ("empty package", named, "assetMismatch", "assetMismatch"),
    ];
    for (case, arguments, error, reason) in rows {
        let host = ModelHost::new(ModelHostLoaders::default());
        let op = tiny_extraction_operation(arguments);
        let request = WorkerRequest {
            extraction: Some(MootAIPayload::encoding(&serde_json::json!({})).unwrap()),
            ..WorkerRequest::empty(1)
        };
        let response = (op.answer)(&request, &host);
        assert_eq!(response.error.as_deref(), Some(error), "{case}");
        assert_eq!(response.error_code.as_deref(), Some("modelOff"), "{case}");
        assert_eq!(host.load_states(), vec![ModelLoadStatus {
            model: "nuextract".into(),
            state: ModelLoadState::Off,
            unit: None,
            reason: Some(reason.into()),
        }], "{case}");
    }
}
