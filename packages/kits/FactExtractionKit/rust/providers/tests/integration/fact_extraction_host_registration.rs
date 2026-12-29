use fact_extraction_kit_providers::fact_extraction_host_registration::fact_extraction_host_registration;
use fact_extraction_kit_providers::tiny_extraction_operation::tiny_extraction_operation;
use model_runtime_kit::{ModelHost, ModelHostError, ModelHostLoaders, ModelLoadState};
use model_runtime_kit::protocol::{HealthRequest, MootAIPayload, WorkerRequest};
use serde_json::json;
use crate::gliclass_host_fixture::{descriptor, empty_descriptor, ONNX_MEMBER};
use fact_extraction_kit_providers::test_support::OnnxSelectorFolder;

fn host() -> ModelHost {
    let mut loaders = ModelHostLoaders::default();
    loaders.register_backend(fact_extraction_host_registration(|_| None));
    loaders.register_operation(tiny_extraction_operation(vec![]));
    ModelHost::new(loaders)
}

#[test]
fn fact_extraction_host_registration_records_finder_placement() {
    let Some(paths) = std::env::var_os("MOOT_GLICLASS_ONNX_MEMBERS").filter(|value| !value.is_empty()) else {
        println!("skip gliclass-onnx-placement: MOOT_GLICLASS_ONNX_MEMBERS is unset or empty");
        return;
    };
    for directory in std::env::split_paths(&paths) {
        let descriptor = descriptor(&directory, &ONNX_MEMBER);
        let host = host();
        host.load_backend(&descriptor, None).unwrap_or_else(|error| panic!("{}: {error:?}", directory.display()));
        let states = host.load_states();
        let state = states.iter().find(|state| state.model == descriptor.package_id).expect("finder load state");
        assert!(matches!(state.state, ModelLoadState::Running | ModelLoadState::RunningLower), "{}: {state:?}", directory.display());
        assert!(state.unit.is_some(), "finder load lost its placement: {state:?}");
        host.unload_backend(&descriptor.package_id);
    }
}

#[test]
fn fact_extraction_host_registration_does_not_match_a_memberless_gliclass() {
    assert!(host().loaders().backend_loader_for(&empty_descriptor()).is_none());
}

#[test]
fn a_candle_form_arctic_member_is_refused_as_asset_mismatch() {
    let dir = tempfile::tempdir().unwrap();
    let manifest = json!({"schema_version": 1, "architecture": "arctic-finder-member-v1",
        "head_hidden_size": 1, "temperature": 1.0,
        "heads": {"categories": {"kind": "multilabel", "labels": ["age"]}}});
    std::fs::write(dir.path().join("member_manifest.json"), serde_json::to_vec(&manifest).unwrap()).unwrap();
    std::fs::write(dir.path().join("model.safetensors"), b"placeholder weights").unwrap();
    let mut descriptor = descriptor(dir.path(), &["member_manifest.json", "model.safetensors"]);
    descriptor.architecture = "arctic-finder-member-v1".into();
    descriptor.package_id = descriptor.derived_package_id().unwrap();
    let refusal = (fact_extraction_host_registration(|_| None).load)(&descriptor, None).err();
    assert_eq!(refusal, Some(ModelHostError::Failed("assetMismatch".into())));
}

#[test]
fn a_standalone_arctic_selector_loads_on_onnx_only() {
    let runtime = onnx_runtime_lib::initialize(None).is_ok();
    let rows = [
        ("candle form", false, &["selector_manifest.json", "config.json", "model.safetensors"][..], Some(ModelHostError::Failed("assetMismatch".into()))),
        ("onnx form", true, &["selector_manifest.json", "model.onnx", "vocab.txt"][..], None),
    ];
    for (case, onnx, assets, expected) in rows {
        if onnx && !runtime { println!("skip {case}: ONNX Runtime unavailable"); continue; }
        let dir = tempfile::tempdir().unwrap();
        let mut fixture = OnnxSelectorFolder::default();
        fixture.model = onnx;
        let digest = fixture.write(dir.path());
        if !onnx {
            std::fs::write(dir.path().join("config.json"), b"{}").unwrap();
            std::fs::write(dir.path().join("model.safetensors"), b"placeholder weights").unwrap();
        }
        let mut descriptor = descriptor(dir.path(), assets);
        descriptor.architecture = "arctic-cls-multihead-v1".into();
        descriptor.package_id = descriptor.derived_package_id().unwrap();
        let result = (fact_extraction_host_registration(move |_| Some(digest.clone())).load)(&descriptor, None).err();
        assert_eq!(result, expected, "{case}");
    }
}

fn gliclass_onnx_member() -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    let manifest = json!({
        "schema_version": 2, "architecture": "gliclass-finder-member-v1", "runtime": "gliclass-onnx",
        "labels": ["age", "name"], "max_labels": 2, "sequence_length": 8, "temperature": 1.0,
        "class_token_pooling": "first",
        "inputs": [
            {"name": "input_high", "dtype": "Float16"}, {"name": "input_mid", "dtype": "Float16"},
            {"name": "input_low", "dtype": "Float16"}, {"name": "attention_mask", "dtype": "Float16"},
            {"name": "label_pool", "dtype": "Float16"}],
        "id_split": {"base": 64, "inputs": ["input_high", "input_mid", "input_low"], "dtype": "Float16",
            "rule": "id = (high * 64 + mid) * 64 + low"}});
    std::fs::write(dir.path().join("member_manifest.json"), serde_json::to_vec(&manifest).unwrap()).unwrap();
    let tokenizer = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../Tests/Conformance/gliclass_tokenizer_v1.json");
    std::fs::copy(tokenizer, dir.path().join("tokenizer.json")).unwrap();
    std::fs::write(dir.path().join("model.onnx"), b"").unwrap();
    dir
}

#[test]
fn fact_extraction_host_registration_routes_a_gliclass_member_by_architecture() {
    let dir = gliclass_onnx_member();
    let session_refusal = if onnx_runtime_lib::initialize(None).is_ok() { "assetMismatch" } else { "unavailableBackend" };
    let rows = [("gliclass-onnx", session_refusal), ("gliclass-candle", "unsupportedPackage")];
    for (architecture, wire) in rows {
        let mut descriptor = descriptor(dir.path(), &["member_manifest.json", "tokenizer.json", "model.onnx"]);
        descriptor.architecture = architecture.into();
        descriptor.package_id = descriptor.derived_package_id().unwrap();
        let refusal = (fact_extraction_host_registration(|_| None).load)(&descriptor, None).err();
        assert_eq!(refusal, Some(ModelHostError::Failed(wire.into())), "{architecture}");
    }
}

macro_rules! operation_case {
    ($name:ident, $field:ident, $payload:expr, $expected:expr) => {
        #[test]
        fn $name() {
            let request = WorkerRequest { $field: Some($payload), ..WorkerRequest::empty(1) };
            let host = host();
            assert_eq!(host.loaders().operation_for(&request).map(|operation| operation.name.as_str()), $expected);
        }
    };
}
operation_case!(fact_extraction_host_registration_extraction, extraction,
    MootAIPayload::encoding(&serde_json::json!({})).unwrap(), Some("extraction"));
operation_case!(fact_extraction_host_registration_shaped_prompt, shaped_prompt,
    MootAIPayload::encoding(&serde_json::json!({})).unwrap(), Some("extraction"));
operation_case!(fact_extraction_host_registration_health, health, HealthRequest {}, None);
