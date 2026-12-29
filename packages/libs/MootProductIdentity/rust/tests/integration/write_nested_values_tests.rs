use crate::scratch_dir::{read_config, tmp_dir};
use moot_product_identity::settings::write_nested_values;
use serde_json::{json, Value};
use std::path::PathBuf;

#[test]
fn write_nested_values_nested_set() {
    let dir = tmp_dir("nested");
    let file = dir.join("config.json");
    std::fs::write(&file, r#"{"recall_compression":{"profiles":{"fast":{"ort_library":"/old","threads":"2"}},"other":"x"},"daemon":{"stats_store":"/s"}}"#).unwrap();
    write_nested_values(&dir, &[
        (&["recall_compression", "profiles", "fast", "ort_library"], "/new/libonnxruntime.dylib"),
        (&["recall_compression", "profiles", "a.b", "ort_library"], "/x"),
    ]).unwrap();
    let actual = read_config(&dir);
    assert_eq!(actual, json!({"recall_compression":{"profiles":{"fast":{"ort_library":"/new/libonnxruntime.dylib","threads":"2"},"a.b":{"ort_library":"/x"}},"other":"x"},"daemon":{"stats_store":"/s"}}));
}

#[test]
fn write_nested_values_missing_directory() {
    let dir = tmp_dir("nested");
    let config = dir.join("missing/config");
    write_nested_values(&config, &[
        (&["recall_compression", "profiles", "fast", "ort_library"], "/x"),
    ]).unwrap();
    let actual = read_config(&config);
    assert_eq!(actual, json!({"recall_compression":{"profiles":{"fast":{"ort_library":"/x"}}}}));
}

#[cfg(unix)]
fn refusal_unchanged(contents: &str, reason: &str) {
    use std::os::unix::fs::symlink;
    let dir = tmp_dir("nested");
    let target = dir.join("target.json");
    let link = dir.join("config.json");
    let middle = dir.join("middle");
    std::fs::write(&target, contents).unwrap();
    symlink("target.json", &middle).unwrap();
    symlink("middle", &link).unwrap();
    let error = write_nested_values(&dir, &[
        (&["daemon", "stats_store"], "/changed"),
        (&["recall_compression", "profiles", "fast", "ort_library"], "/x"),
    ]).unwrap_err();
    assert_eq!(error, reason);
    assert_eq!(std::fs::read(&target).unwrap(), contents.as_bytes());
    assert_eq!(std::fs::read_link(&link).unwrap(), PathBuf::from("middle"));
    assert_eq!(std::fs::read_link(&middle).unwrap(), PathBuf::from("target.json"));
    let mut entries: Vec<_> = std::fs::read_dir(&*dir).unwrap().map(|e| e.unwrap().file_name()).collect();
    entries.sort();
    assert_eq!(entries, ["config.json", "middle", "target.json"]);
}

#[cfg(unix)]
macro_rules! refusal_cases {
    ($( $name:ident: ($contents:expr, $reason:expr) ),+ $(,)?) => {
        $(#[test] fn $name() { refusal_unchanged($contents, $reason); })+
    };
}

#[cfg(unix)]
refusal_cases! {
    write_nested_values_refusal_unchanged_string: (r#"{"recall_compression":{"profiles":"text"}}"#, "config.json recall_compression.profiles is not a JSON object"),
    write_nested_values_refusal_unchanged_null: (r#"{"recall_compression":{"profiles":{"fast":null}}}"#, "config.json recall_compression.profiles.fast is not a JSON object"),
    write_nested_values_refusal_unchanged_number: (r#"{"recall_compression":42}"#, "config.json recall_compression is not a JSON object"),
}

#[cfg(unix)]
#[test]
fn write_nested_values_link_mode() {
    use std::os::unix::fs::{symlink, PermissionsExt};
    let dir = tmp_dir("nested");
    let target = dir.join("target.json");
    let link = dir.join("config.json");
    let middle = dir.join("middle");
    std::fs::write(&target, r#"{"other":"kept"}"#).unwrap();
    std::fs::set_permissions(&target, std::fs::Permissions::from_mode(0o600)).unwrap();
    symlink("target.json", &middle).unwrap();
    symlink("middle", &link).unwrap();
    write_nested_values(&dir, &[
        (&["recall_compression", "profiles", "fast", "ort_library"], "/x"),
    ]).unwrap();
    let actual: Value = serde_json::from_slice(&std::fs::read(&target).unwrap()).unwrap();
    assert_eq!(actual, json!({"other":"kept","recall_compression":{"profiles":{"fast":{"ort_library":"/x"}}}}));
    assert_eq!(std::fs::read_link(&link).unwrap(), PathBuf::from("middle"));
    assert_eq!(std::fs::read_link(&middle).unwrap(), PathBuf::from("target.json"));
    assert_eq!(std::fs::metadata(&target).unwrap().permissions().mode() & 0o777, 0o600);
    let mut entries: Vec<_> = std::fs::read_dir(&*dir).unwrap().map(|e| e.unwrap().file_name()).collect();
    entries.sort();
    assert_eq!(entries, ["config.json", "middle", "target.json"]);
}
