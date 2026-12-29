use super::{onnx_member_files, MemberFiles};
use model_runtime_kit::RuntimeFailure;
use std::path::Path;

pub(super) fn arctic_member_files(directory: &Path) -> Result<MemberFiles, RuntimeFailure> {
    if directory.join("selector.aimodel").exists() {
        return Err(RuntimeFailure::UnsupportedPackage);
    }
    onnx_member_files(directory)
}
