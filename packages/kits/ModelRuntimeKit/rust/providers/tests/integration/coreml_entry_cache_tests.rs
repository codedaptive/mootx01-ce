// codechi:test zit
use model_runtime_kit_providers::coreml_entry;
use crate::entry_test_support::{write_entry, ONNX};
use std::path::Path;
use model_runtime_kit::ModelCompiledEntry;

#[cfg(unix)]
fn link(target: &Path, at: &Path) { std::os::unix::fs::symlink(target, at).unwrap(); }
#[cfg(windows)]
fn link(target: &Path, at: &Path) { std::os::windows::fs::symlink_dir(target, at).unwrap(); }
#[test]
fn coreml_entry_reads_the_core_ml_cache() {
    let rows: [(&str, &dyn Fn(&Path), ModelCompiledEntry); 7] = [
        ("compiled", &|cache| write_entry(&cache.join("123"), ONNX, Some("0_static_mlprogram")),
         ModelCompiledEntry::InPlace),
        ("no cache", &|_| {}, ModelCompiledEntry::Missing),
        ("another model", &|cache| write_entry(&cache.join("123"), "/models/other.onnx", Some("0_static_mlprogram")),
         ModelCompiledEntry::Missing),
        ("no partition", &|cache| write_entry(&cache.join("123"), ONNX, None), ModelCompiledEntry::Missing),
        ("linked entry", &|cache| {
            write_entry(&cache.with_extension("real"), ONNX, Some("0_static_mlprogram"));
            std::fs::create_dir_all(cache).unwrap();
            link(&cache.with_extension("real"), &cache.join("123"));
        }, ModelCompiledEntry::Missing),
        ("two entries, unpartitioned first", &|cache| {
            write_entry(&cache.join("123"), ONNX, None);
            write_entry(&cache.join("456"), ONNX, Some("0_static_mlprogram"));
        }, ModelCompiledEntry::InPlace),
        ("two entries, partitioned first", &|cache| {
            write_entry(&cache.join("123"), ONNX, Some("0_static_mlprogram"));
            write_entry(&cache.join("456"), ONNX, None);
        }, ModelCompiledEntry::InPlace),
    ];
    for (name, setup, expected) in rows {
        let root = std::env::temp_dir().join(format!("coreml-entry-{}", uuid::Uuid::new_v4()));
        setup(&root.join("cache"));
        assert_eq!(coreml_entry(&root.join("cache"), Path::new(ONNX)), expected, "{name}");
        std::fs::remove_dir_all(&root).ok();
    }
}

#[cfg(unix)]
#[test]
fn coreml_entry_reads_an_unlistable_plan_folder_on_unix_permissions() {
    use std::os::unix::fs::PermissionsExt;

    let rows = [
        ("in place beside an unlistable folder", None, Some(("456", "0_static_mlprogram")), "123", 0o100,
         ModelCompiledEntry::InPlace),
        ("unlistable plan folder", Some("0_static_mlprogram"), None, "123", 0o100, ModelCompiledEntry::Unreadable),
        ("unsearchable partition", Some("0_static_mlprogram"), None, "123/0_static_mlprogram", 0o600,
         ModelCompiledEntry::Unreadable),
        ("in place beside an unsearchable partition", Some("0_static_mlprogram"), Some(("123", "1_static_mlprogram")),
         "123/0_static_mlprogram", 0o600, ModelCompiledEntry::InPlace),
    ];
    for (name, partition, beside, locked, mode, expected) in rows {
        let root = std::env::temp_dir().join(format!("coreml-entry-{}", uuid::Uuid::new_v4()));
        let cache = root.join("cache");
        write_entry(&cache.join("123"), ONNX, partition);
        let locked = cache.join(locked);
        std::fs::set_permissions(&locked, std::fs::Permissions::from_mode(mode)).unwrap();
        if let Some((entry, partition)) = beside {
            write_entry(&cache.join(entry), ONNX, Some(partition));
        }
        let actual = coreml_entry(&cache, Path::new(ONNX));
        std::fs::set_permissions(&locked, std::fs::Permissions::from_mode(0o700)).unwrap();
        std::fs::remove_dir_all(&root).unwrap();
        assert_eq!(actual, expected, "{name}");
    }
}
