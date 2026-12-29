// codechi:test rit
#![cfg(target_os = "macos")]

#[path = "../col_support.rs"]
mod col_support;

use model_runtime_kit::compile_ahead::{self, CompileOutcome};
use model_runtime_kit::{ModelComputeUnit, ModelHostLoaders, ModelPackageDescriptor};
use model_runtime_kit_providers::llmlingua_host_registration;

#[test]
#[ignore = "requires ONNX Runtime: set ORT_DYLIB_PATH to the library"]
fn compile_neural_engine_reports_missing_cache_directory() {
    let library = std::fs::canonicalize(std::env::var_os("ORT_DYLIB_PATH").expect("ORT_DYLIB_PATH"))
        .expect("runtime library path");
    onnx_runtime_lib::initialize(Some(&library)).expect("initialize ONNX Runtime");
    let root = std::env::temp_dir().join(format!("mrk-no-cache-{}", uuid::Uuid::new_v4()));
    std::fs::create_dir(&root).expect("create test directory");
    let graph = root.join("model.onnx");
    std::fs::write(&graph, b"placeholder").expect("write placeholder model");
    let mut runtime = col_support::streamed_asset(&library);
    runtime.name = "ort-library".into();
    let assets = vec![col_support::streamed_asset(&graph), runtime];
    let mut descriptor = ModelPackageDescriptor {
        package_id: String::new(), checkpoint_revision: "test".into(), tokenizer_hash: String::new(),
        architecture: "llmlingua2-mbert-onnx".into(), precision: col_support::PRECISION_FP16.into(),
        backend_abi: "onnx-llmlingua2-token-scores-v2".into(), adapter_version: "1".into(),
        supported_task_kinds: ["token-scoring".into(), "structured-generation".into()].into_iter().collect(),
        languages: ["multilingual".into()].into_iter().collect(), input_limit: 512, output_limit: 512,
        installed_bytes: assets.iter().map(|asset| asset.bytes).sum(), estimated_peak_bytes: 1, assets,
    };
    descriptor.package_id = descriptor.derived_package_id().expect("package id");
    let home_file = root.join("home-file");
    std::fs::write(&home_file, b"not a directory").expect("write home file");
    let old_home = std::env::var_os("HOME");
    std::env::set_var("HOME", home_file.join("child"));
    let loaders = ModelHostLoaders {
        backend_registrations: vec![llmlingua_host_registration(None)], ..Default::default()
    };
    let result = compile_ahead::compile(&descriptor, &loaders, &[ModelComputeUnit::NeuralEngine], None, |_, _| {});
    match old_home {
        Some(home) => std::env::set_var("HOME", home),
        None => std::env::remove_var("HOME"),
    }
    std::fs::remove_dir_all(&root).expect("remove test directory");
    assert_eq!(result.len(), 1);
    assert_eq!(result[0].model, descriptor.package_id);
    assert_eq!(result[0].unit, ModelComputeUnit::NeuralEngine);
    match &result[0].outcome {
        CompileOutcome::Failed(reason) => {
            assert!(reason.contains("neural-engine"), "{reason}");
            assert!(reason.contains("model cache directory could not be created"), "{reason}");
        }
        outcome => panic!("expected failed/no-rung with cache-dir cause, got {outcome:?}"),
    }
}
