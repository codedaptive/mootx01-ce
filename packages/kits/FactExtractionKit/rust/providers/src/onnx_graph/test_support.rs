use onnx_runtime_lib::OnnxRuntimeError;
use std::path::{Path, PathBuf};

pub(super) type Cache = Result<Option<&'static str>, &'static str>;
pub(super) type CacheForm = Result<Option<String>, String>;

pub(super) const DEFAULT: &str = "/caches/onnx-coreml";
pub(super) const DIR: Cache = Ok(Some(DEFAULT));
pub(super) const NO_DIR: Cache = Ok(None);
pub(super) const NOT_CREATED: &str = "model cache directory could not be created at /nonexistent/onnx-cache: denied";

pub(super) fn default_dir(default: Result<&'static str, ()>) -> Result<PathBuf, OnnxRuntimeError> {
    default.map(PathBuf::from).map_err(|_| OnnxRuntimeError::CacheDirNotCreated {
        path: "/nonexistent/onnx-cache".into(), message: "denied".into() })
}

pub(super) fn received(cache: &Result<Option<&Path>, OnnxRuntimeError>) -> CacheForm {
    cache.as_ref().map(|dir| dir.map(|dir| dir.display().to_string())).map_err(ToString::to_string)
}

pub(super) fn expected(cache: Cache) -> CacheForm {
    cache.map(|dir| dir.map(str::to_string)).map_err(str::to_string)
}
