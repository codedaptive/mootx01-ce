// codechi:test zut
use super::link_target_stays_in_lib;
use std::path::Path;

#[test]
fn link_target_stays_in_lib_cases() {
    let mut failed = Vec::new();
    for (name, folder, target, expected) in [
        ("file at root", "", "libonnxruntime.so.1", true),
        ("dot at root", "", "./libonnxruntime.so.1.30.0", true),
        ("descend then ascend", "", "a/../b", true),
        ("parent within root", "sub", "../libonnxruntime.so", true),
        ("backslash parents within root", "sub/deeper", "..\\..\\x", true),
        ("empty target", "", "", false),
        ("parent escape", "", "../x", false),
        ("backslash parent escape", "", "..\\x", false),
        ("nested parent escape", "sub", "../../x", false),
        ("intermediate escape", "", "a/../../x", false),
        ("absolute target", "", "/usr/lib/libonnxruntime.so", false),
        ("backslash rooted", "", "\\x", false),
        ("unc target", "", "\\\\server\\share\\x", false),
        ("drive absolute", "", "C:\\x", false),
        ("drive relative", "", "c:x", false),
        ("embedded newline", "", "lib\nonnxruntime.so", false),
        ("trailing newline", "", "x\n", false),
    ] {
        if std::panic::catch_unwind(|| {
            assert_eq!(link_target_stays_in_lib(Path::new(folder), Path::new(target)), expected, "{name}");
        }).is_err() {
            failed.push(name);
        }
    }
    assert!(failed.is_empty(), "failed cases: {failed:?}");
}
