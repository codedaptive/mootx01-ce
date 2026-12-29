use std::path::{Path, PathBuf};

use corpus_kit::encoder::{EncoderError, PlacementUnit};
use model_runtime_kit::process_policy::{self, EngineRefusalRule};
use onnx_runtime_lib::OnnxRuntimeError;

use crate::onnx_call_bounds::OnnxCallBounds;

use super::OnnxGraphSet;

impl OnnxGraphSet {
    #[allow(clippy::too_many_arguments)]
    pub fn open_under_rule_for_test(directory: &Path, artifact: &str, model_id: &str,
                                    cache_dir: &Result<PathBuf, OnnxRuntimeError>,
                                    unit: PlacementUnit, rule: EngineRefusalRule, refused_in_process: fn() -> bool,
                                    note_refusal: fn()) -> Result<Self, EncoderError> {
        Self::open_with(directory, artifact, model_id, cache_dir, unit, rule, refused_in_process, note_refusal,
            process_policy::onnx_intra_op_threads(), OnnxCallBounds::live())
    }
}
