use serde::Deserialize;

#[derive(Deserialize)]
struct Keys {
    inputs: Vec<Input>,
    id_split: IdSplit,
}

#[derive(Deserialize)]
struct Input {
    name: String,
    dtype: String,
}

#[derive(Deserialize)]
struct IdSplit {
    base: serde_json::Value,
    inputs: Vec<String>,
    dtype: String,
}

pub(crate) fn onnx_member_keys(manifest: &[u8], inputs: &[&str]) -> bool {
    let Ok(keys) = serde_json::from_slice::<Keys>(manifest) else {
        return false;
    };
    let inputs_match = keys.inputs.len() == inputs.len()
        && keys.inputs.iter().zip(inputs).all(|(input, &name)| input.name == name && input.dtype == "Float16");
    inputs_match
        && keys.id_split.base.as_u64() == Some(64)
        && inputs.get(..3).is_some_and(|split| keys.id_split.inputs == split)
        && keys.id_split.dtype == "Float16"
}

#[cfg(test)]
#[path = "onnx_member_keys_tests.rs"]
mod tests;
