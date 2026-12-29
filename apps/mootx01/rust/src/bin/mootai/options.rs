use std::path::PathBuf;

use model_runtime_kit::ModelComputeUnit;

#[derive(Debug, Default, PartialEq)]
pub(super) struct Options {
    pub(super) span_encoder: Option<PathBuf>,
    pub(super) minilm_span_encoder: Option<PathBuf>,
    pub(super) pair_scorer: Option<PathBuf>,
    pub(super) gpu_first: Vec<String>,
    pub(super) start_unit: Option<ModelComputeUnit>,
    pub(super) threads: Option<usize>,
    pub(super) nuextract: Vec<String>,
}
