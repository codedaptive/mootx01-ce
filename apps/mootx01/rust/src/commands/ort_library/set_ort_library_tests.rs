// codechi:test zit
use crate::commands::ort_library::OrtLibraryOutcome;
use serde_json::json;

#[path = "test_support.rs"]
mod test_support;
use test_support::run;

const OLD_LIB: &str = r"C:\Users\x\AppData\Local\Programs\lib";
const OLD_CONFIG: &str = r#"{ "other": "keep", "recall_compression": { "model": "small", "ort_library": "C:\\Users\\x\\AppData\\Local\\Programs\\lib\\onnxruntime.dll" } }"#;
const OUTSIDE_CONFIG: &str = r#"{ "other": "keep", "recall_compression": { "model": "small", "ort_library": "C:\\Users\\x\\custom\\onnxruntime.dll" } }"#;
const NEW_CONFIG: &str = r#"{ "other": "keep", "recall_compression": { "model": "small", "ort_library": NEW } }"#;
const PROFILE_OLD_CONFIG: &str = r#"{ "other": "keep", "recall_compression": { "model": "small", "profiles": { "a": { "ort_library": "C:\\Users\\x\\AppData\\Local\\Programs\\lib\\onnxruntime.dll" } } } }"#;
const BOTH_OLD_CONFIG: &str = r#"{ "other": "keep", "recall_compression": { "model": "small", "ort_library": "C:\\Users\\x\\AppData\\Local\\Programs\\lib\\onnxruntime.dll", "profiles": { "a": { "ort_library": "c:/users/x/appdata/local/programs/lib/onnxruntime.dll" } } } }"#;
const ONE_PROFILE_OLD_CONFIG: &str = r#"{ "other": "keep", "recall_compression": { "model": "small", "profiles": { "a": { "ort_library": "C:\\Users\\x\\AppData\\Local\\Programs\\lib\\onnxruntime.dll" }, "b": { "ort_library": "D:\\rt\\onnxruntime.dll" } } } }"#;

#[test]
fn set_ort_library_replacing_cases() {
    let cases = [
        ("old value replaced", Some(OLD_CONFIG), Some(OLD_LIB), OrtLibraryOutcome::Written, None),
        ("new value kept", Some(NEW_CONFIG), Some(OLD_LIB), OrtLibraryOutcome::Kept, None),
        ("outside value kept", Some(OUTSIDE_CONFIG), Some(OLD_LIB), OrtLibraryOutcome::Kept, Some(r"C:\Users\x\custom\onnxruntime.dll")),
        ("old value kept without replace_under", Some(OLD_CONFIG), None, OrtLibraryOutcome::Kept, Some(r"C:\Users\x\AppData\Local\Programs\lib\onnxruntime.dll")),
        ("no config", None, Some(OLD_LIB), OrtLibraryOutcome::Written, None),
    ];
    for (name, initial, replace_under, outcome, kept_value) in cases {
        let (written, library_text) = run(initial, replace_under, outcome, name);
        let expected = if initial.is_none() {
            json!({"recall_compression": {"ort_library": library_text}})
        } else {
            json!({"other": "keep", "recall_compression": {"model": "small", "ort_library": kept_value.unwrap_or(&library_text)}})
        };
        assert_eq!(written, expected, "{name}");
    }
}

#[test]
fn set_ort_library_replacing_profile_cases() {
    let cases = [
        ("profile only old", PROFILE_OLD_CONFIG, false, false),
        ("top level and profile old", BOTH_OLD_CONFIG, true, false),
        ("one profile old", ONE_PROFILE_OLD_CONFIG, false, true),
    ];
    for (name, initial, has_top, has_profile_b) in cases {
        let (written, library_text) = run(Some(initial), Some(OLD_LIB), OrtLibraryOutcome::Written, name);
        let expected = match (has_top, has_profile_b) {
            (true, false) => json!({"other": "keep", "recall_compression": {"model": "small", "ort_library": library_text, "profiles": {"a": {"ort_library": library_text}}}}),
            (false, true) => json!({"other": "keep", "recall_compression": {"model": "small", "profiles": {"a": {"ort_library": library_text}, "b": {"ort_library": r"D:\rt\onnxruntime.dll"}}}}),
            _ => json!({"other": "keep", "recall_compression": {"model": "small", "profiles": {"a": {"ort_library": library_text}}}}),
        };
        assert_eq!(written, expected, "{name}");
    }
}

const SIBLING_CONFIG: &str = r#"{ "other": "keep", "recall_compression": { "model": "small", "ort_library": "C:\\Users\\x\\AppData\\Local\\Programs\\lib\\onnxruntime.dll", "profiles": { "a": { "device": "cpu", "ort_library": "C:\\Users\\x\\AppData\\Local\\Programs\\lib\\onnxruntime.dll" } } } }"#;
const DOTTED_PROFILE_CONFIG: &str = r#"{ "recall_compression": { "profiles": { "a.b": { "ort_library": "C:\\Users\\x\\AppData\\Local\\Programs\\lib\\onnxruntime.dll" } } } }"#;
const DUPLICATE_KEY_CONFIG: &str = r#"{ "other": "first", "other": "second", "recall_compression": { "ort_library": "C:\\Users\\x\\AppData\\Local\\Programs\\lib\\onnxruntime.dll" } }"#;

#[test]
fn set_ort_library_replacing_nested_cases() {
    let cases: [(&str, &str, fn(&str) -> serde_json::Value); 2] = [
        ("sibling keys kept", SIBLING_CONFIG, |library| json!({"other": "keep", "recall_compression": {"model": "small", "ort_library": library, "profiles": {"a": {"device": "cpu", "ort_library": library}}}})),
        ("profile name with a dot", DOTTED_PROFILE_CONFIG, |library| json!({"recall_compression": {"profiles": {"a.b": {"ort_library": library}}}})),
    ];
    for (name, initial, expected) in cases {
        let (written, library_text) = run(Some(initial), Some(OLD_LIB), OrtLibraryOutcome::Written, name);
        assert_eq!(written, expected(&library_text), "{name}");
    }
}

#[test]
fn set_ort_library_replacing_refuses_duplicate_key() {
    let root = crate::test_support::ScratchDir::new("ort-set-duplicate");
    std::fs::create_dir_all(&*root).unwrap();
    let library = root.join("onnxruntime.dll");
    std::fs::write(&library, b"runtime").unwrap();
    let config = root.join("config.json");
    std::fs::write(&config, DUPLICATE_KEY_CONFIG).unwrap();
    let outcome = super::set_ort_library_replacing(&root, &library, Some(std::path::Path::new(OLD_LIB)));
    assert_eq!(outcome, Err("config.json is unreadable".to_string()));
    assert_eq!(std::fs::read_to_string(&config).unwrap(), DUPLICATE_KEY_CONFIG);
}
