// codechi:test zut
use std::ffi::OsStr;
use std::path::{Path, PathBuf};

use super::default_cache_dir_path;

#[test]
fn the_cache_dir_is_under_home_on_macos_and_under_temp_otherwise() {
    let rows: [(bool, Option<&str>, &str, &str); 4] = [
        (true, Some("/Users/ana"), "/tmp/x", "/Users/ana/Library/Caches/mootx01/onnx-coreml"),
        (true, None, "/tmp/x", "/tmp/x/mootx01-onnx-coreml"),
        (true, Some(""), "/tmp/x", "/tmp/x/mootx01-onnx-coreml"),
        (false, Some("/home/ana"), "/tmp/x", "/tmp/x/mootx01-onnx-coreml"),
    ];
    for (is_macos, home, temp_dir, expected) in rows {
        assert_eq!(
            default_cache_dir_path(is_macos, home.map(OsStr::new), Path::new(temp_dir)),
            PathBuf::from(expected),
            "{is_macos} {home:?} {temp_dir}"
        );
    }
}
