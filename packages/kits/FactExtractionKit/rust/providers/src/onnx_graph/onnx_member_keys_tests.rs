// codechi:test zut
use super::*;
use serde_json::{json, Value};

const ARCTIC: [&str; 4] = ["input_high", "input_mid", "input_low", "attention_mask"];
const GLICLASS: [&str; 5] = ["input_high", "input_mid", "input_low", "attention_mask", "label_pool"];
const GLICLASS_MASKED: [&str; 6] =
    ["input_high", "input_mid", "input_low", "attention_mask", "label_pool", "text_mask"];

fn manifest(edit: impl FnOnce(&mut Value)) -> Vec<u8> {
    let mut value = json!({
        "inputs": [
            {"name": "input_high", "dtype": "Float16"},
            {"name": "input_mid", "dtype": "Float16"},
            {"name": "input_low", "dtype": "Float16"},
            {"name": "attention_mask", "dtype": "Float16"}],
        "id_split": {"base": 64, "inputs": ["input_high", "input_mid", "input_low"], "dtype": "Float16",
            "rule": "id = (high * 64 + mid) * 64 + low"}});
    edit(&mut value);
    serde_json::to_vec(&value).unwrap()
}

fn with_label_pool(m: &mut Value) {
    m["inputs"].as_array_mut().unwrap().push(json!({"name": "label_pool", "dtype": "Float16"}));
}

fn with_text_mask(m: &mut Value) {
    with_label_pool(m);
    m["inputs"].as_array_mut().unwrap().push(json!({"name": "text_mask", "dtype": "Float16"}));
}

#[test]
fn onnx_member_keys_accepts_only_the_base64_float16_split() {
    let rows: [(&str, Vec<u8>, &[&str], bool); 14] = [
        ("the FA keys", manifest(|_| {}), &ARCTIC, true),
        ("no inputs", manifest(|m| { m.as_object_mut().unwrap().remove("inputs"); }), &ARCTIC, false),
        ("no id_split", manifest(|m| { m.as_object_mut().unwrap().remove("id_split"); }), &ARCTIC, false),
        ("three inputs", manifest(|m| { m["inputs"].as_array_mut().unwrap().pop(); }), &ARCTIC, false),
        ("inputs reordered", manifest(|m| m["inputs"].as_array_mut().unwrap().swap(0, 1)), &ARCTIC, false),
        ("input renamed", manifest(|m| m["inputs"][3]["name"] = json!("mask")), &ARCTIC, false),
        ("int64 input", manifest(|m| m["inputs"][0]["dtype"] = json!("Int64")), &ARCTIC, false),
        ("base 256", manifest(|m| m["id_split"]["base"] = json!(256)), &ARCTIC, false),
        ("split over two planes", manifest(|m| m["id_split"]["inputs"] = json!(["input_high", "input_low"])), &ARCTIC, false),
        ("float32 split", manifest(|m| m["id_split"]["dtype"] = json!("Float32")), &ARCTIC, false),
        ("not JSON", b"{".to_vec(), &ARCTIC, false),
        ("the GLiClass keys", manifest(with_label_pool), &GLICLASS, true),
        ("the GLiClass keys against the Arctic inputs", manifest(with_label_pool), &ARCTIC, false),
        ("the GLiClass keys with text_mask", manifest(with_text_mask), &GLICLASS_MASKED, true),
    ];
    for (case, bytes, inputs, accepted) in rows {
        assert_eq!(onnx_member_keys(&bytes, inputs), accepted, "{case}");
    }
}
