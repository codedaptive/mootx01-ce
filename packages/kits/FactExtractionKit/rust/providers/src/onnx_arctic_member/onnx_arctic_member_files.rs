use super::onnx_arctic_member_parts::onnx_arctic_member_parts;
use std::path::Path;

pub fn onnx_arctic_member_files(directory: &Path) -> Result<Vec<String>, String> {
    onnx_arctic_member_parts(directory).map(|parts| parts.files)
}

#[cfg(test)]
#[path = "onnx_arctic_member_files_tests.rs"]
mod tests;
