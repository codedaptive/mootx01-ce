// codechi:test rit
use std::path::{Path, PathBuf};

use model_runtime_kit::{ModelComputeUnit, RungFailure};
use onnx_runtime_lib::{ComputeUnit, ListRefusal, ListRefusalClass, NoProviderGap, OnnxRuntimeError, RungError};

use super::rung_failure_of;
use crate::onnx_session_maker::OnnxSessionMaker;

fn failed(unit: ComputeUnit, error: &str) -> RungError {
    RungError::Failed { unit, refusals: vec![ListRefusal { list: "list-a", class: ListRefusalClass::Other, error: error.into() }] }
}

#[test]
fn each_error_keeps_its_kind_and_only_a_providers_error_under_a_failed_default_reads_the_defaults_cause() {
    let not_created = || OnnxRuntimeError::CacheDirNotCreated { path: "/c".into(), message: "denied".into() };
    let rows: [(&str, Result<PathBuf, OnnxRuntimeError>, ModelComputeUnit, RungError, RungFailure<String>); 6] = [
        ("failed error, failed default on the engine", Err(not_created()), ModelComputeUnit::NeuralEngine,
            failed(ComputeUnit::NeuralEngine, "boom"),
            RungFailure::Failed("no neural-engine provider list opened the model: list-a: boom".into())),
        ("failed error, failed default on the gpu", Err(not_created()), ModelComputeUnit::Gpu,
            failed(ComputeUnit::Gpu, "boom"),
            RungFailure::Failed("no gpu provider list opened the model: list-a: boom".into())),
        ("providers error, failed default on the engine", Err(not_created()), ModelComputeUnit::NeuralEngine,
            RungError::Providers(OnnxRuntimeError::CacheDirNotCreated { path: "/other".into(), message: "x".into() }),
            RungFailure::Absent("model cache directory could not be created at /c: denied".into())),
        ("gap error, failed default on the gpu", Err(not_created()), ModelComputeUnit::Gpu,
            RungError::Gap(NoProviderGap { unit: ComputeUnit::Gpu }),
            RungFailure::Absent("no gpu provider in this library".into())),
        ("failed error, failed default on the cpu", Err(not_created()), ModelComputeUnit::Cpu,
            failed(ComputeUnit::Cpu, "boom"),
            RungFailure::Failed("no cpu provider list opened the model: list-a: boom".into())),
        ("failed error, resolved default on the engine", Ok("/c".into()), ModelComputeUnit::NeuralEngine,
            failed(ComputeUnit::NeuralEngine, "boom"),
            RungFailure::Failed("no neural-engine provider list opened the model: list-a: boom".into())),
    ];
    for (name, cache_dir, unit, error, expected) in rows {
        let maker = OnnxSessionMaker::new(PathBuf::from("/nonexistent/rung-failure-graphs"), "Art".into(), 1, cache_dir);
        assert_eq!(rung_failure_of(&maker, unit, error, Path::new("/g.onnx")), expected, "{name}");
    }
}

#[cfg(target_os = "macos")]
#[test]
fn an_engine_refusal_under_a_failed_default_keeps_the_bare_refusal_text() {
    let maker = OnnxSessionMaker::new(PathBuf::from("/nonexistent/rung-failure-graphs"), "Art".into(), 1,
        Err(OnnxRuntimeError::CacheDirNotCreated { path: "/c".into(), message: "denied".into() }));
    let error = failed(ComputeUnit::NeuralEngine, "Failed to create MLModel while building the execution plan");
    assert_eq!(rung_failure_of(&maker, ModelComputeUnit::NeuralEngine, error, Path::new("/g.onnx")),
        RungFailure::Refused("Failed to create MLModel while building the execution plan".into()));
}

#[cfg(target_os = "macos")]
#[test]
fn an_engine_refusal_under_a_resolved_default_clears_the_plan_from_the_rung_cache_dir() {
    let maker = OnnxSessionMaker::new(PathBuf::from("/nonexistent/rung-failure-graphs"), "Art".into(), 1,
        Ok(PathBuf::from("/nonexistent/rung-failure-cache")));
    let error = failed(ComputeUnit::NeuralEngine, "Failed to create MLModel while building the execution plan");
    assert_eq!(rung_failure_of(&maker, ModelComputeUnit::NeuralEngine, error, Path::new("/g.onnx")),
        RungFailure::Refused("Failed to create MLModel while building the execution plan; \
            the plan was discarded and 0 cache entries removed".into()));
}
