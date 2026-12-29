use super::MEMBER_MANIFEST;
use crate::onnx_graph::onnx_external_weights;
use std::path::Path;

pub fn onnx_gliclass_member_files(directory: &Path) -> Result<Vec<String>, String> {
    let refusal = || "invalid GLiClass finder member".to_string();
    let files = [MEMBER_MANIFEST, "model.onnx", "tokenizer.json"];
    if !files.iter().all(|name| directory.join(name).is_file()) {
        return Err(refusal());
    }
    let weights = onnx_external_weights(directory).map_err(|_| refusal())?;
    Ok(files.into_iter().map(String::from).chain(weights).collect())
}

#[cfg(test)]
#[path = "onnx_gliclass_member_files_tests.rs"]
mod tests;
