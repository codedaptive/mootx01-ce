use crate::onnx_graph::onnx_external_weights;
use model_runtime_kit::RuntimeFailure;
use std::path::Path;

const MODEL: &str = "model.onnx";
const RECEIPT: &str = "model.onnx.export-receipt.json";

/// Lists the selector's model files: `model.onnx`, its external weight files, then the export receipt when its entry
/// is a regular file (any stat failure lists none). A missing model or unreadable external-data references are `AssetMismatch`; a receipt entry that is not
/// a regular file (symlink, directory, FIFO) is `UnsupportedPackage`, read without following links.
pub(super) fn selector_model_files(directory: &Path) -> Result<Vec<String>, RuntimeFailure> {
    if !directory.join(MODEL).is_file() {
        return Err(RuntimeFailure::AssetMismatch);
    }
    let weights = onnx_external_weights(directory).map_err(|_| RuntimeFailure::AssetMismatch)?;
    let receipt = match std::fs::symlink_metadata(directory.join(RECEIPT)) {
        Ok(metadata) if metadata.is_file() => Some(RECEIPT.to_string()),
        Ok(_) => return Err(RuntimeFailure::UnsupportedPackage),
        Err(_) => None,
    };
    Ok([MODEL.to_string()].into_iter().chain(weights).chain(receipt).collect())
}

#[cfg(test)]
#[path = "selector_model_files_tests.rs"]
mod tests;
