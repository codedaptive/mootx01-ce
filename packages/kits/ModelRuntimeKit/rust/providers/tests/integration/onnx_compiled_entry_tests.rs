// codechi:test zit
use crate::entry_test_support::{regular_file, write_entry, ONNX};
use model_runtime_kit_providers::onnx_compiled_entry;
use model_runtime_kit::{ModelCompiledEntry, ModelComputeUnit};
use onnx_runtime_lib::OnnxRuntimeError;
use std::path::Path;

type Row = (&'static str, Option<fn(&Path)>, Option<fn() -> OnnxRuntimeError>, [(ModelComputeUnit, ModelCompiledEntry); 3]);

fn absent(_: &Path) {}

fn entry_in_place(cache: &Path) {
    write_entry(&cache.join("123"), ONNX, Some("0_static_mlprogram"));
}

fn not_created() -> OnnxRuntimeError {
    OnnxRuntimeError::CacheDirNotCreated { path: "/x".into(), message: "denied".into() }
}

fn not_utf8() -> OnnxRuntimeError {
    OnnxRuntimeError::CacheDirNotUtf8("/x".into())
}

fn check(rows: [Row; 6]) {
    for (state, setup, error, units) in rows {
        let root = std::env::temp_dir().join(format!("onnx-compiled-entry-{}", uuid::Uuid::new_v4()));
        let cache = root.join("cache");
        if let Some(setup) = setup {
            setup(&cache);
        }
        for (unit, expected) in units {
            let passed = error.map_or_else(|| Ok(setup.map(|_| cache.as_path())), |make_error| Err(make_error()));
            assert_eq!(onnx_compiled_entry(unit, passed, Path::new(ONNX)), expected, "{state} {unit:?}");
        }
        std::fs::remove_dir_all(&root).ok();
    }
}

#[cfg(target_os = "macos")]
#[test]
fn onnx_compiled_entry_reads_core_ml_for_the_engine_and_gpu_on_macos() {
    check([
        ("no cache dir", None, None, [
            (ModelComputeUnit::Cpu, ModelCompiledEntry::None),
            (ModelComputeUnit::NeuralEngine, ModelCompiledEntry::Missing),
            (ModelComputeUnit::Gpu, ModelCompiledEntry::Missing),
        ]),
        ("default cache dir failed", None, Some(not_created), [
            (ModelComputeUnit::Cpu, ModelCompiledEntry::None),
            (ModelComputeUnit::NeuralEngine, ModelCompiledEntry::Unreadable),
            (ModelComputeUnit::Gpu, ModelCompiledEntry::Unreadable),
        ]),
        ("cache dir not UTF-8", None, Some(not_utf8), [
            (ModelComputeUnit::Cpu, ModelCompiledEntry::None),
            (ModelComputeUnit::NeuralEngine, ModelCompiledEntry::Unreadable),
            (ModelComputeUnit::Gpu, ModelCompiledEntry::Unreadable),
        ]),
        ("absent", Some(absent), None, [
            (ModelComputeUnit::Cpu, ModelCompiledEntry::None),
            (ModelComputeUnit::NeuralEngine, ModelCompiledEntry::Missing),
            (ModelComputeUnit::Gpu, ModelCompiledEntry::Missing),
        ]),
        ("entry in place", Some(entry_in_place), None, [
            (ModelComputeUnit::Cpu, ModelCompiledEntry::None),
            (ModelComputeUnit::NeuralEngine, ModelCompiledEntry::InPlace),
            (ModelComputeUnit::Gpu, ModelCompiledEntry::InPlace),
        ]),
        ("cache is a regular file", Some(regular_file), None, [
            (ModelComputeUnit::Cpu, ModelCompiledEntry::None),
            (ModelComputeUnit::NeuralEngine, ModelCompiledEntry::Unreadable),
            (ModelComputeUnit::Gpu, ModelCompiledEntry::Unreadable),
        ]),
    ]);
}

#[cfg(not(target_os = "macos"))]
#[test]
fn onnx_compiled_entry_reads_no_cache_off_macos() {
    let none = [
        (ModelComputeUnit::Cpu, ModelCompiledEntry::None),
        (ModelComputeUnit::NeuralEngine, ModelCompiledEntry::None),
        (ModelComputeUnit::Gpu, ModelCompiledEntry::None),
    ];
    check([("no cache dir", None, None, none), ("default cache dir failed", None, Some(not_created), none),
        ("cache dir not UTF-8", None, Some(not_utf8), none), ("absent", Some(absent), None, none),
        ("entry in place", Some(entry_in_place), None, none), ("cache is a regular file", Some(regular_file), None, none)]);
}
