use serde_json::{json, Value};

pub(crate) fn with_onnx_member_keys(member: &mut Value) {
    let mut inputs: Vec<Value> = ["input_high", "input_mid", "input_low", "attention_mask", "label_pool"]
        .iter()
        .map(|name| json!({"name": name, "dtype": "Float16"}))
        .collect();
    if member["text_features"] == json!(true) {
        inputs.push(json!({"name": "text_mask", "dtype": "Float16"}));
    }
    member["inputs"] = json!(inputs);
    member["id_split"] = json!({"base": 64, "inputs": ["input_high", "input_mid", "input_low"], "dtype": "Float16"});
}
