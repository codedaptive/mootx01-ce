// codechi:test zit
use model_runtime_kit::*;
use std::{fs, path::PathBuf, sync::Arc};
use uuid::Uuid;

struct TestDirectory(PathBuf);
impl TestDirectory {
    fn new() -> Self {
        let path = std::env::temp_dir().join(format!("memory-preference-strict-{}", Uuid::new_v4()));
        fs::create_dir(&path).unwrap();
        Self(path)
    }
}
impl Drop for TestDirectory {
    fn drop(&mut self) { let _ = fs::remove_dir_all(&self.0); }
}

struct NoLoad;
impl ModelRuntimeBackendFactory for NoLoad {
    fn load(&self, _: &ModelPackageDescriptor) -> Result<Box<dyn ModelRuntimeBackend>, RuntimeFailure> {
        Err(RuntimeFailure::UnavailableBackend)
    }
}

#[test]
fn a_json_integer_literal_is_read() {
    let dir = TestDirectory::new();
    assert_eq!(read_memory_preference(&dir.0), Ok(None));
    for (input, value) in [("42", 42), (" 42\n", 42), ("\t42\r\n", 42),
        ("9223372036854775807", i64::MAX)] {
        fs::write(dir.0.join(RUNTIME_MEMORY_PREFERENCE_FILE), input).unwrap();
        assert_eq!(read_memory_preference(&dir.0), Ok(Some(value)), "input {input:?}");
    }
}

#[test]
fn anything_but_one_json_integer_literal_is_refused_with_resource_denied() {
    let dir = TestDirectory::new();
    let vectors: &[(&str, &[u8])] = &[
        ("plus", b"+42"), ("leading zero", b"042"), ("fraction", b"42.0"),
        ("fraction exponent", b"4.2e1"), ("exponent", b"42e0"), ("string", b"\"42\""),
        ("empty", b""), ("whitespace only", b"   "), ("two values", b"42 43"),
        ("hex", b"0x2A"), ("nonbreaking space", "\u{00a0}42".as_bytes()),
        ("byte order mark", "\u{feff}42".as_bytes()), ("overflow", b"9223372036854775808"),
        ("negative zero", b"-0"), ("null", b"null"), ("array", b"[42]"),
        ("invalid utf8", &[0xff]), ("zero", b"0"), ("negative", b"-42"),
    ];
    let mut failures = Vec::new();
    for (name, input) in vectors {
        fs::write(dir.0.join(RUNTIME_MEMORY_PREFERENCE_FILE), input).unwrap();
        let result = read_memory_preference(&dir.0);
        if result != Err(RuntimeFailure::ResourceDenied) {
            failures.push(format!("{name}: {result:?}"));
        }
    }
    assert!(failures.is_empty(), "refused vectors: {}", failures.join(", "));
}

#[test]
fn an_unreadable_preference_is_resource_denied() {
    let dir = TestDirectory::new();
    let file = dir.0.join(RUNTIME_MEMORY_PREFERENCE_FILE);
    fs::create_dir(&file).unwrap();
    assert_eq!(read_memory_preference(&dir.0), Err(RuntimeFailure::ResourceDenied), "directory at preference path");
    fs::remove_dir(&file).unwrap();
    fs::write(&file, b"42").unwrap();
    #[cfg(unix)] {
        use std::os::unix::fs::PermissionsExt;
        let original = fs::metadata(&file).unwrap().permissions();
        fs::set_permissions(&file, fs::Permissions::from_mode(0o000)).unwrap();
        let readable = fs::read(&file).is_ok();
        let result = read_memory_preference(&dir.0);
        fs::set_permissions(&file, original).unwrap();
        if !readable {
            assert_eq!(result, Err(RuntimeFailure::ResourceDenied), "mode 000 preference");
        }
    }
}

#[test]
fn a_write_stores_the_bare_decimal_literal() {
    let dir = TestDirectory::new();
    write_memory_preference(&dir.0, 123).unwrap();
    assert_eq!(fs::read(dir.0.join(RUNTIME_MEMORY_PREFERENCE_FILE)).unwrap(), b"123");
}

#[test]
fn a_write_the_filesystem_refuses_is_resource_denied() {
    let dir = TestDirectory::new();
    let target = dir.0.join("absent");
    for value in [0, -1] {
        assert_eq!(write_memory_preference(&target, value), Err(RuntimeFailure::ResourceDenied), "value {value}");
        assert!(!target.exists(), "value {value} must not create a directory");
    }
    fs::write(&target, b"keep me").unwrap();
    assert_eq!(write_memory_preference(&target, 42), Err(RuntimeFailure::ResourceDenied));
    assert_eq!(fs::read(&target).unwrap(), b"keep me");
}

#[test]
fn a_refused_preference_leaves_the_budget_unchanged() {
    let dir = TestDirectory::new();
    fs::write(dir.0.join(RUNTIME_MEMORY_PREFERENCE_FILE), b"+42").unwrap();
    let manager = ModelRuntimeManager::new(1_000, RuntimeHostPolicy::Inline, Arc::new(NoLoad), 60_000);
    let result = apply_memory_preference(&dir.0, &manager);
    assert_eq!(manager.memory_budget_bytes(), 1_000, "refused preference must not mutate budget");
    assert_eq!(result, Err(RuntimeFailure::ResourceDenied));
}
