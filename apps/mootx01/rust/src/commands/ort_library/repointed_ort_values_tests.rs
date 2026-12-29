// codechi:test zut
use super::repointed_ort_values;
use serde_json::json;
use std::path::Path;

const OLD_LIB: &str = r"C:\Users\x\AppData\Local\Programs\lib";
const OLD: &str = r"C:\Users\x\AppData\Local\Programs\lib\onnxruntime.dll";
const TOP: &[&str] = &["recall_compression", "ort_library"];
const PROFILE_A: &[&str] = &["recall_compression", "profiles", "a", "ort_library"];
const PROFILE_DOTTED: &[&str] = &["recall_compression", "profiles", "a.b", "ort_library"];

#[test]
fn repointed_ort_values_cases() {
    let cases: [(&str, serde_json::Value, &[&[&str]]); 11] = [
        ("top level old", json!({"recall_compression": {"ort_library": OLD, "other": 1}}), &[TOP]),
        ("case and slashes", json!({"recall_compression": {"ort_library": "c:/users/X/appdata/local/programs/LIB/onnxruntime.dll"}}), &[TOP]),
        ("profile only", json!({"recall_compression": {"profiles": {"a": {"ort_library": OLD}}}}), &[PROFILE_A]),
        ("top and profile", json!({"recall_compression": {"ort_library": OLD, "profiles": {"a": {"ort_library": OLD}}}}), &[TOP, PROFILE_A]),
        ("one profile old", json!({"recall_compression": {"profiles": {"a": {"ort_library": OLD}, "b": {"ort_library": r"D:\rt\onnxruntime.dll"}}}}), &[PROFILE_A]),
        ("profile name with a dot", json!({"recall_compression": {"profiles": {"a.b": {"ort_library": OLD}}}}), &[PROFILE_DOTTED]),
        ("sibling prefix", json!({"recall_compression": {"ort_library": r"C:\Users\x\AppData\Local\Programs\lib2\onnxruntime.dll"}}), &[]),
        ("non-string", json!({"recall_compression": {"ort_library": 7, "profiles": {"a": {"ort_library": null}}}}), &[]),
        ("absent key", json!({"recall_compression": {"other": 1}}), &[]),
        ("absent section", json!({}), &[]),
        ("profile not object", json!({"recall_compression": {"profiles": {"a": OLD}}}), &[]),
    ];
    for (name, root, expected) in cases {
        assert_eq!(repointed_ort_values(&root, Path::new(OLD_LIB)), expected, "{name}");
    }
}
