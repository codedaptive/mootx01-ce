// codechi:test rit
use crate::refusal_clear_ending::refusal_clear_ending;
use onnx_runtime_lib::OnnxRuntimeError;
use std::path::PathBuf;

#[test]
fn refusal_clear_ending_reports_the_cache_clear_outcome() {
    for (name, cleared, expected) in [
        (
            "cache entries removed",
            Ok(2),
            "; the plan was discarded and 2 cache entries removed",
        ),
        (
            "cache entries not removed",
            Err(OnnxRuntimeError::CacheDirNotRemoved {
                entries: vec![(PathBuf::from("/cache/1"), "busy".to_string())],
            }),
            "; the plan was discarded; its cache entries could not be removed: model cache entries could not be removed: /cache/1: busy",
        ),
    ] {
        assert_eq!(refusal_clear_ending(&cleared), expected, "{name}");
    }
}
