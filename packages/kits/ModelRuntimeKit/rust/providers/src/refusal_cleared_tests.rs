// codechi:test rit
use crate::refusal_cleared::refusal_cleared;
use model_runtime_kit::RungFailure;
use onnx_runtime_lib::OnnxRuntimeError;
use std::cell::RefCell;
use std::path::{Path, PathBuf};

#[test]
fn a_refusal_clears_its_cached_graph_and_reports_the_outcome() {
    for (name, failure, cache_dir, cleared, expected, expected_calls) in [
        ("refused with a cache", RungFailure::Refused("plan".to_string()), Some("/cache"), Ok(2),
         RungFailure::Refused("plan; the plan was discarded and 2 cache entries removed".to_string()),
         vec![(PathBuf::from("/cache"), PathBuf::from("/graphs/a.onnx"))]),
        ("failed", RungFailure::Failed("boom".to_string()), Some("/cache"), Ok(2),
         RungFailure::Failed("boom".to_string()), vec![]),
        ("absent", RungFailure::Absent("no gpu".to_string()), Some("/cache"), Ok(2),
         RungFailure::Absent("no gpu".to_string()), vec![]),
        ("refused with no cache", RungFailure::Refused("plan".to_string()), None, Ok(2),
         RungFailure::Refused("plan".to_string()), vec![]),
        ("refused with a cache the clear fails on", RungFailure::Refused("plan".to_string()), Some("/cache"),
         Err(OnnxRuntimeError::CacheDirNotRemoved { entries: vec![(PathBuf::from("/cache/1"), "busy".into())] }),
         RungFailure::Refused("plan; the plan was discarded; its cache entries could not be removed: model cache entries could not be removed: /cache/1: busy".to_string()),
         vec![(PathBuf::from("/cache"), PathBuf::from("/graphs/a.onnx"))]),
    ] {
        let calls = RefCell::new(Vec::new());
        let result = refusal_cleared(failure, cache_dir.map(Path::new), Path::new("/graphs/a.onnx"), |cache: &Path, graph: &Path| {
            calls.borrow_mut().push((cache.to_path_buf(), graph.to_path_buf()));
            cleared.clone()
        });
        assert_eq!(result, expected, "{name}");
        assert_eq!(calls.into_inner(), expected_calls, "{name}");
    }
}
