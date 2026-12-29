// codechi:test zut
use super::*;
use serde_json::{json, Value};

fn member(edit: impl FnOnce(&mut Value), model: bool) -> tempfile::TempDir {
    let mut manifest = json!({
        "schema_version": 2, "architecture": "gliclass-finder-member-v1", "runtime": "gliclass-onnx",
        "labels": ["age", "name"], "max_labels": 2, "sequence_length": 512, "temperature": 1.0,
        "class_token_pooling": "first",
        "inputs": [
            {"name": "input_high", "dtype": "Float16"}, {"name": "input_mid", "dtype": "Float16"},
            {"name": "input_low", "dtype": "Float16"}, {"name": "attention_mask", "dtype": "Float16"},
            {"name": "label_pool", "dtype": "Float16"}],
        "id_split": {"base": 64, "inputs": ["input_high", "input_mid", "input_low"], "dtype": "Float16"}
    });
    edit(&mut manifest);
    let folder = tempfile::tempdir().unwrap();
    std::fs::write(folder.path().join("member_manifest.json"), serde_json::to_vec(&manifest).unwrap()).unwrap();
    std::fs::write(folder.path().join("tokenizer.json"), b"{}").unwrap();
    if model {
        std::fs::write(folder.path().join("model.onnx"), b"").unwrap();
    }
    folder
}

#[test]
fn load_gliclass_finder_member_requires_the_onnx_keys_and_files() {
    let refusal = || Err("invalid GLiClass finder member".to_string());
    let rows = [
        ("valid", member(|_| {}, true), Ok(vec!["age".to_string(), "name".to_string()])),
        ("no inputs", member(|m| { m.as_object_mut().unwrap().remove("inputs"); }, true), refusal()),
        ("no id_split", member(|m| { m.as_object_mut().unwrap().remove("id_split"); }, true), refusal()),
        ("text_features true with 5 inputs", member(|m| m["text_features"] = json!(true), true), refusal()),
        ("candle runtime", member(|m| m["runtime"] = json!("gliclass-candle"), true), refusal()),
        ("no model.onnx", member(|_| {}, false), refusal()),
    ];
    for (case, folder, expected) in rows {
        assert_eq!(load_gliclass_finder_member(folder.path()).map(|member| member.labels), expected, "{case}");
    }
}
