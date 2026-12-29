use super::onnx_arctic_selector_parts::onnx_arctic_selector_parts;
use super::selector_parts_error::SelectorPartsError;
use std::path::Path;

/// Lists the files of an ONNX Arctic selector package, or the text of the first check it fails; a model-file
/// failure is its runtime code's text.
pub fn onnx_arctic_selector_files(directory: &Path, expected_template_sha256: &str) -> Result<Vec<String>, String> {
    onnx_arctic_selector_parts(directory, expected_template_sha256).map(|parts| parts.files).map_err(|error| match error {
        SelectorPartsError::Invalid(text) => text,
        SelectorPartsError::Failure(failure) => failure.to_string(),
    })
}

#[cfg(test)]
#[path = "onnx_arctic_selector_files_tests.rs"]
mod tests;
