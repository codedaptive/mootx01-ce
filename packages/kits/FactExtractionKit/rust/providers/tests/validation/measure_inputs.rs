use crate::env_path::env_path;
use std::path::PathBuf;

/// The ship folder and the test-set file from `MOOT_JUDGE_SHIP_DIR` and
/// `MOOT_JUDGE_TEST_SET`, or `None` (after saying which is missing) when
/// either is unset or empty. With both set, the ONNX packages need a
/// non-empty `ORT_DYLIB_PATH` to load their runtime.
pub fn measure_inputs() -> Option<(PathBuf, PathBuf)> {
    let read = |name: &str| {
        let value = env_path(name);
        if value.is_none() { println!("{name} is unset or empty: judge validation skipped") }
        value
    };
    let ship_dir = read("MOOT_JUDGE_SHIP_DIR")?;
    let test_set = read("MOOT_JUDGE_TEST_SET")?;
    assert!(env_path("ORT_DYLIB_PATH").is_some(), "ORT_DYLIB_PATH must be set for the ONNX packages");
    Some((ship_dir, test_set))
}
