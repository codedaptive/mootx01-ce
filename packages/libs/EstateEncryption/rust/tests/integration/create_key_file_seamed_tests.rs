use estate_encryption::{create_key_file_seamed, MigrationError};
use std::cell::{Cell, RefCell};
use std::fs::{self, File, OpenOptions};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};

static COUNTER: AtomicUsize = AtomicUsize::new(0);
const TEMP_NAME: &str = ".db.key.create-0123456789abcdef";

struct TestDirectory(PathBuf);

impl TestDirectory {
    fn new() -> Self {
        loop {
            let path = std::env::temp_dir().join(format!(
                "ee-create-key-seamed-{}-{}",
                std::process::id(),
                COUNTER.fetch_add(1, Ordering::Relaxed)
            ));
            match fs::create_dir(&path) {
                Ok(()) => return Self(path),
                Err(e) if e.kind() == io::ErrorKind::AlreadyExists => continue,
                Err(e) => panic!("create test directory: {e}"),
            }
        }
    }
}

impl Drop for TestDirectory {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap();
    }
}

fn open_temp(directory: &Path) -> io::Result<(PathBuf, File)> {
    let path = directory.join(TEMP_NAME);
    let file = OpenOptions::new().write(true).create_new(true).open(&path)?;
    Ok((path, file))
}

fn assert_unavailable(result: estate_encryption::MigrationResult<()>, directory: &Path, expected_detail: &str) {
    match result {
        Err(MigrationError::InstallKeyUnavailable { path, detail }) => {
            assert_eq!(path, directory.join("db.key").display().to_string());
            assert_eq!(detail, expected_detail);
        }
        other => panic!("expected InstallKeyUnavailable, got {other:?}"),
    }
}

#[test]
fn create_key_file_seamed_opener_failure_stops_before_pin_and_leaves_directory_empty() {
    let root = TestDirectory::new();
    let directory = root.0.join("keys");
    let pin_called = Cell::new(false);
    let stage_called = Cell::new(false);
    let publish_called = Cell::new(false);

    let result = create_key_file_seamed(
        &directory,
        b"secret-key",
        |_| Err(io::Error::other("owner-only access list: GetTokenInformation failed: injected")),
        |_| { pin_called.set(true); Ok(()) },
        |_, _| { stage_called.set(true); Ok(()) },
        |_, _| { publish_called.set(true); Ok(()) },
    );

    assert_unavailable(result, &directory, "create: owner-only access list: GetTokenInformation failed: injected");
    assert_eq!(fs::read_dir(&directory).unwrap().count(), 0);
    assert!(!pin_called.get());
    assert!(!stage_called.get());
    assert!(!publish_called.get());
}

#[test]
fn create_key_file_seamed_pin_failure_removes_temp_without_staging_or_publishing() {
    let root = TestDirectory::new();
    let directory = root.0.join("keys");
    let stage_called = Cell::new(false);
    let publish_called = Cell::new(false);

    let result = create_key_file_seamed(
        &directory,
        b"secret-key",
        open_temp,
        |_| Err(io::Error::other("owner-only access list: the volume keeps no access lists")),
        |_, _| { stage_called.set(true); Ok(()) },
        |_, _| { publish_called.set(true); Ok(()) },
    );

    assert_unavailable(result, &directory, "create: owner-only access list: the volume keeps no access lists");
    assert!(!directory.join(TEMP_NAME).exists());
    assert!(!directory.join("db.key").exists());
    assert_eq!(fs::read_dir(&directory).unwrap().count(), 0);
    assert!(!stage_called.get());
    assert!(!publish_called.get());
}

#[test]
fn create_key_file_seamed_pin_failure_preserves_existing_key() {
    let root = TestDirectory::new();
    let key_path = root.0.join("db.key");
    fs::write(&key_path, b"keep-me").unwrap();

    let result = create_key_file_seamed(
        &root.0,
        b"secret-key",
        open_temp,
        |_| Err(io::Error::other("owner-only access list: the volume keeps no access lists")),
        |_, _| panic!("stage must not be called"),
        |_, _| panic!("publish must not be called"),
    );

    assert_unavailable(result, &root.0, "create: owner-only access list: the volume keeps no access lists");
    assert_eq!(fs::read(&key_path).unwrap(), b"keep-me");
    assert!(!root.0.join(TEMP_NAME).exists());
}

#[test]
fn create_key_file_seamed_runs_seams_in_order_and_publishes_key() {
    let root = TestDirectory::new();
    let directory = root.0.join("keys");
    let calls = RefCell::new(Vec::new());

    let result = create_key_file_seamed(
        &directory,
        b"secret-key",
        |directory| { calls.borrow_mut().push("open"); open_temp(directory) },
        |_| { calls.borrow_mut().push("pin"); Ok(()) },
        |mut file, key| { calls.borrow_mut().push("stage"); file.write_all(key) },
        |temp, path| { calls.borrow_mut().push("publish"); fs::hard_link(temp, path) },
    );

    assert!(result.is_ok(), "creation failed: {result:?}");
    assert_eq!(*calls.borrow(), ["open", "pin", "stage", "publish"]);
    assert_eq!(fs::read(directory.join("db.key")).unwrap(), b"secret-key");
    assert!(!directory.join(TEMP_NAME).exists());
}
