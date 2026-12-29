// codechi:test rit
use std::path::PathBuf;

use onnx_runtime_lib::{ComputeUnit, OnnxRuntimeError, RungError};

use super::OnnxSessionMaker;
use crate::shape_ladder::InferenceShape;

fn maker(cache_dir: Result<PathBuf, OnnxRuntimeError>) -> OnnxSessionMaker {
    OnnxSessionMaker::new(PathBuf::from("/nonexistent/session-maker-graphs"), "Art".into(), 1, cache_dir)
}

fn not_created() -> OnnxRuntimeError {
    OnnxRuntimeError::CacheDirNotCreated { path: "/c".into(), message: "denied".into() }
}

#[test]
fn a_failed_cache_dir_default_fails_the_gpu_and_engine_rungs_with_its_cause() {
    let shape = InferenceShape { rows: 1, length: 32 };
    for failed in [not_created(), OnnxRuntimeError::CacheDirNotUtf8("/c".into())] {
        for unit in [ComputeUnit::Gpu, ComputeUnit::NeuralEngine] {
            let opened = maker(Err(failed.clone())).open_rung(shape, unit).err();
            assert_eq!(opened, Some(RungError::Providers(failed.clone())), "{unit:?} {failed:?}");
        }
    }
}
