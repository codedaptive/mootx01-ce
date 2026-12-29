// codechi:test zit
use crate::entry_test_support::{write_entry, ONNX};
use model_runtime_kit_providers::onnx_compiled_entry_from_default;
use model_runtime_kit::ModelCompiledEntry::{self, InPlace, Missing, Unreadable};
use model_runtime_kit::ModelComputeUnit::{self, Cpu, Gpu, NeuralEngine};
use onnx_runtime_lib::OnnxRuntimeError;
use std::path::{Path, PathBuf};

type Row = (&'static str, Option<fn(&Path)>, [(ModelComputeUnit, ModelCompiledEntry); 3]);

fn entry_in_place(cache: &Path) {
    write_entry(&cache.join("123"), ONNX, Some("0_static_mlprogram"));
}

fn nothing(_: &Path) {}

#[cfg(target_os = "macos")]
const ROWS: [Row; 3] = [
    ("default not created", None, [(Cpu, ModelCompiledEntry::None), (NeuralEngine, Unreadable), (Gpu, Unreadable)]),
    ("entry in the default", Some(entry_in_place), [(Cpu, ModelCompiledEntry::None), (NeuralEngine, InPlace), (Gpu, InPlace)]),
    ("nothing in the default", Some(nothing), [(Cpu, ModelCompiledEntry::None), (NeuralEngine, Missing), (Gpu, Missing)]),
];

#[cfg(not(target_os = "macos"))]
const ROWS: [Row; 3] = {
    const NONE: [(ModelComputeUnit, ModelCompiledEntry); 3] =
        [(Cpu, ModelCompiledEntry::None), (NeuralEngine, ModelCompiledEntry::None), (Gpu, ModelCompiledEntry::None)];
    [("default not created", None, NONE), ("entry in the default", Some(entry_in_place), NONE),
        ("nothing in the default", Some(nothing), NONE)]
};

#[test]
fn onnx_compiled_entry_from_default_threads_the_default_per_unit() {
    for (state, setup, units) in ROWS {
        let root = std::env::temp_dir().join(format!("onnx-compiled-entry-from-default-{}", uuid::Uuid::new_v4()));
        let cache = root.join("cache");
        let default: Result<PathBuf, OnnxRuntimeError> = match setup {
            Some(setup) => { setup(&cache); Ok(cache) }
            None => Err(OnnxRuntimeError::CacheDirNotCreated { path: "/x".into(), message: "denied".into() }),
        };
        for (unit, expected) in units {
            assert_eq!(onnx_compiled_entry_from_default(unit, &default, Path::new(ONNX)), expected, "{state} {unit:?}");
        }
        std::fs::remove_dir_all(&root).ok();
    }
}
