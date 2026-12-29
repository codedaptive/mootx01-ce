#![allow(dead_code)]

use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

pub fn runtime_library() -> PathBuf {
    let path = PathBuf::from(std::env::var_os("ORT_DYLIB_PATH").expect("ORT_DYLIB_PATH must name a runtime library file"));
    assert!(path.is_file(), "ORT_DYLIB_PATH must name a runtime library file: {}", path.display());
    path
}

pub fn model_path() -> PathBuf {
    let path = PathBuf::from(std::env::var_os("MOOT_ORL_ENCODER_ONNX").expect("MOOT_ORL_ENCODER_ONNX must name an encoder model file"));
    assert!(path.is_file(), "MOOT_ORL_ENCODER_ONNX must name an encoder model file: {}", path.display());
    path
}

pub fn fresh_dir(tag: &str) -> PathBuf {
    let nanos = SystemTime::now().duration_since(UNIX_EPOCH).expect("fixture timestamp").as_nanos();
    let path = std::env::temp_dir().join(format!("orl-{tag}-{}-{nanos}", std::process::id()));
    std::fs::create_dir(&path).expect("create a new fixture directory");
    path
}
