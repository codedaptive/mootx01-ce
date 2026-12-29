// codechi:test zut
use super::placed_cache::placed_cache;
use super::placed_rung::placed_rung;
use model_runtime_kit::{ModelComputeUnit, RungFailure};
use onnx_runtime_lib::{ComputeUnit, ListRefusal, ListRefusalClass, OnnxRuntimeError, RungError};
use std::cell::{Cell, RefCell};
use std::path::{Path, PathBuf};

const GRAPH: &str = "/graphs/a.onnx";
const CONTENTION: &str = "Failed to create MLModel while building the execution plan";

struct Session<'a>(&'a Cell<usize>);

impl Drop for Session<'_> {
    fn drop(&mut self) { self.0.set(self.0.get() + 1); }
}

#[test]
fn placed_rung_clears_an_engine_check_refusal() {
    let npu = ModelComputeUnit::NeuralEngine;
    let refused = |text: &str| Err(RungFailure::Refused(text.to_string()));
    let cleared = || vec![(PathBuf::from("/cache"), PathBuf::from(GRAPH))];
    for (name, unit, on_macos, cache, contended, check, expected, checked, clears, expected_drops) in [
        ("engine check refuses", npu, true, Some("/cache"), false, Some("plan refused"),
         refused("plan refused; the plan was discarded and 1 cache entries removed"), vec![PathBuf::from("/cache")], cleared(), 1),
        ("engine check passes", npu, true, Some("/cache"), false, None,
         Ok("session"), vec![PathBuf::from("/cache")], vec![], 0),
        ("GPU rung", ModelComputeUnit::Gpu, true, Some("/cache"), false, Some("plan refused"),
         Ok("session"), vec![], vec![], 0),
        ("not macOS", npu, false, Some("/cache"), false, Some("plan refused"),
         Ok("session"), vec![], vec![], 0),
        ("no cache", npu, true, None, false, Some("plan refused"),
         Ok("session"), vec![], vec![], 0),
        ("open hits Core ML contention", npu, true, Some("/cache"), true, Some("plan refused"),
         refused("Failed to create MLModel while building the execution plan; the plan was discarded and 1 cache entries removed"), vec![], cleared(), 0),
    ] {
        let drops = Cell::new(0);
        let check_calls = RefCell::new(Vec::new());
        let clear_calls = RefCell::new(Vec::new());
        let result = placed_rung(unit, on_macos, cache.map(Path::new), Path::new(GRAPH),
            |_| match contended {
                true => Err(RungError::Failed { unit: ComputeUnit::NeuralEngine,
                    refusals: vec![ListRefusal { list: "coreml", class: ListRefusalClass::Other, error: CONTENTION.into() }] }),
                false => Ok(Session(&drops)),
            },
            |c| { check_calls.borrow_mut().push(c.to_path_buf()); check.map(str::to_string) },
            |c: &Path, g: &Path| {
                assert_eq!(drops.get(), expected_drops, "{name}");
                clear_calls.borrow_mut().push((c.to_path_buf(), g.to_path_buf()));
                Ok(1)
            });
        assert_eq!(drops.get(), expected_drops, "{name}");
        assert_eq!(result.as_ref().map(|_| "session").map_err(Clone::clone), expected, "{name}");
        assert_eq!(check_calls.into_inner(), checked, "{name}");
        assert_eq!(clear_calls.into_inner(), clears, "{name}");
    }
}

#[test]
fn placed_rung_walks_on_with_no_cache() {
    let denied = || Err(OnnxRuntimeError::CacheDirNotCreated { path: PathBuf::from("/cache"), message: "denied".into() });
    let default = denied();
    let opened_with = RefCell::new(Vec::new());
    let result = placed_rung(ModelComputeUnit::Cpu, true, placed_cache(ModelComputeUnit::Cpu, &default).unwrap(), Path::new(GRAPH),
        |cache| { opened_with.borrow_mut().push(cache.map(Path::to_path_buf)); Ok("session") },
        |_| Some("plan refused".to_string()),
        |_: &Path, _: &Path| Ok(1));
    assert_eq!(result, Ok("session"));
    assert_eq!(opened_with.into_inner(), vec![None]);
}
