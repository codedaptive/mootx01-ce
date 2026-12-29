use std::path::PathBuf;

pub(crate) fn onnx_assets_root(file: &str, test: &str) -> Option<PathBuf> {
    let (Ok(root), Ok(_)) = (std::env::var("MOOT_ONNX_ENCODER_ASSETS"), std::env::var("ORT_DYLIB_PATH")) else {
        eprintln!("{file}: MOOT_ONNX_ENCODER_ASSETS or ORT_DYLIB_PATH unset; {test} did not run");
        return None;
    };
    Some(PathBuf::from(root))
}
