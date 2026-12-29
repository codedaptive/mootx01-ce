use fact_extraction_kit_providers::test_support::onnx_protobuf::{delimited, integer};
use fact_extraction_kit_providers::load_onnx_gliclass_member;
use model_runtime_kit::RuntimeFailure;
use serde_json::{json, Value};
use std::path::Path;

fn onnx_manifest() -> Value {
    json!({
        "schema_version": 2, "architecture": "gliclass-finder-member-v1", "runtime": "gliclass-onnx",
        "labels": ["age", "name"], "max_labels": 2, "sequence_length": 512, "temperature": 1.0,
        "class_token_pooling": "first",
        "inputs": [
            {"name": "input_high", "dtype": "Float16"}, {"name": "input_mid", "dtype": "Float16"},
            {"name": "input_low", "dtype": "Float16"}, {"name": "attention_mask", "dtype": "Float16"},
            {"name": "label_pool", "dtype": "Float16"}],
        "id_split": {"base": 64, "inputs": ["input_high", "input_mid", "input_low"], "dtype": "Float16"}
    })
}

fn member(edit: impl FnOnce(&mut Value), model: bool) -> tempfile::TempDir {
    let folder = tempfile::tempdir().unwrap();
    let mut manifest = onnx_manifest();
    edit(&mut manifest);
    std::fs::write(folder.path().join("member_manifest.json"), serde_json::to_vec(&manifest).unwrap()).unwrap();
    let tokenizer = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../Tests/Conformance/gliclass_tokenizer_v1.json");
    std::fs::copy(tokenizer, folder.path().join("tokenizer.json")).unwrap();
    if model {
        std::fs::write(folder.path().join("model.onnx"), "").unwrap();
    }
    folder
}

fn model_with_missing_weights() -> Vec<u8> {
    let entry = [delimited(1, b"location"), delimited(2, b"missing.weights")].concat();
    let tensor = [integer(1, 1), integer(2, 1), delimited(8, b"w"), delimited(13, &entry), integer(14, 1)].concat();
    let node = [delimited(1, b"w"), delimited(2, b"y"), delimited(4, b"Identity")].concat();
    let tensor_type = integer(1, 1);
    let output_type = delimited(1, &tensor_type);
    let output = [delimited(1, b"y"), delimited(2, &output_type)].concat();
    let graph = [delimited(1, &node), delimited(2, b"g"), delimited(5, &tensor), delimited(12, &output)].concat();
    let opset = [delimited(1, b""), integer(2, 13)].concat();
    [integer(1, 8), delimited(8, &opset), delimited(7, &graph)].concat()
}

#[test]
fn load_onnx_gliclass_member_refuses_unsupported_manifests() {
    let rows = [
        ("candle runtime", member(|m| m["runtime"] = json!("gliclass-candle"), true)),
        ("no inputs", member(|m| { m.as_object_mut().unwrap().remove("inputs"); }, true)),
        ("no id_split", member(|m| { m.as_object_mut().unwrap().remove("id_split"); }, true)),
        ("text_features true with 5 inputs", member(|m| m["text_features"] = json!(true), true)),
        ("text_features false with 6 inputs", member(|m| {
            m["inputs"].as_array_mut().unwrap().push(json!({"name": "text_mask", "dtype": "Float16"}));
        }, true)),
    ];
    for (case, folder) in rows {
        assert_eq!(load_onnx_gliclass_member(folder.path()).err(), Some(RuntimeFailure::UnsupportedPackage), "{case}");
    }
}

#[test]
fn load_onnx_gliclass_member_refuses_invalid_model_assets() {
    let session_refusal = if onnx_runtime_lib::initialize(None).is_ok() {
        RuntimeFailure::AssetMismatch
    } else {
        RuntimeFailure::UnavailableBackend
    };
    let missing_weights = member(|_| {}, false);
    std::fs::write(missing_weights.path().join("model.onnx"), model_with_missing_weights()).unwrap();
    let rows = [
        ("no model.onnx", member(|_| {}, false), RuntimeFailure::AssetMismatch),
        ("zero-byte model.onnx", member(|_| {}, true), session_refusal),
        ("missing external weights", missing_weights, RuntimeFailure::AssetMismatch),
    ];
    for (case, folder, expected) in rows {
        assert_eq!(load_onnx_gliclass_member(folder.path()).err(), Some(expected), "{case}");
    }
}
