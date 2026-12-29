use std::path::PathBuf;

use model_runtime_kit::ModelComputeUnit;

#[derive(Debug, PartialEq)]
pub(super) struct CompileOptions {
    pub(super) packages: Vec<PathBuf>,
    pub(super) units: Vec<ModelComputeUnit>,
    pub(super) selector: Option<PathBuf>,
}
