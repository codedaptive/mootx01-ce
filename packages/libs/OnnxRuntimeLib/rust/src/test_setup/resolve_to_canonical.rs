use std::path::{Path, PathBuf};

pub(crate) fn resolve_to_canonical(_: &Path) -> Option<PathBuf> {
    Some(PathBuf::from("/opt/onnx/libonnxruntime.dylib"))
}
