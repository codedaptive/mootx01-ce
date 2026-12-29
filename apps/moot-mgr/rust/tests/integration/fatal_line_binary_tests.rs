// Test file: over 150 lines, under the 300-line limit for test files (small-files rule 4).
// fatal_line_binary_tests.rs — the fatal-line rule checked on the shipping entry point.
//
// These tests spawn the built moot-mgr binary (`CARGO_BIN_EXE_moot-mgr`) and read what it
// prints, so they test main.rs and the config readers it calls, not a library function. They
// use only APIs and fixtures that predate the fatal-line rule (the estate catalog, the install
// key path, the serial lock), never `moot_mgr::fatal_line`, so the same file builds and runs
// against an entry point that does not redact: that is how they were shown to fail before the
// fix. The redaction marker is written here as its literal text for the same reason. T8 holds
// the serial lock because it writes through the process-wide catalog seam; T13 does not touch
// the seam and takes no lock, nor does T14.
//
// Unix only (registered under `cfg(unix)` in main.rs): T8 serves over an unreadable key;
// T13 runs a one-shot command with a non-UTF-8 environment variable; T14 runs one-shot
// status with an unopenable store path and has a Swift twin. The library vectors are in
// tests/fatal_line_tests.rs, and T7, the failed library host start, is in fatal_line_tests.rs
// beside this file.

use std::ffi::OsStr;
use std::os::unix::ffi::OsStrExt;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::MutexGuard;

use genius_locus_kit::estate_catalog::{EstateCatalog, EstateManifest, EstateManifestEncryption};
use genius_locus_kit::estate_format::EstateFormatVersion;
use persistence_kit::install_key_path;

use crate::{common, serial};

/// The text that stands in for a private path in a fatal line.
const REDACTED: &str = "[private-path]";
/// The control token: 32 characters, over the 16-character minimum the control surface honours.
const TOKEN: &str = "0123456789abcdef0123456789abcdef";
/// The `created` stamp written into the fixture manifest. The catalog never reads the clock.
const CREATED: &str = "2026-10-28T00:00:00Z";
/// The folder with spaces that holds the estates directory. Its words appear nowhere in the
/// fixed text of a fatal line, so any of them on stderr is a leaked path.
const SPACED_FOLDER: &str = "Fatalb Zork Folder";
/// The prefix of the serve path's fatal line.
const SERVE_PREFIX: &str = "moot-mgr: cannot start resident host: ";
/// The exit code of a Rust process that panicked in `main`.
const PANIC_EXIT_CODE: i32 = 101;

/// The space-separated segments of `path`, each of which must be absent from stderr.
fn segments(path: &Path) -> Vec<String> {
    path.to_string_lossy()
        .split(' ')
        .filter(|s| !s.is_empty())
        .map(str::to_string)
        .collect()
}

fn assert_no_segment(text: &str, path: &Path) {
    for segment in segments(path) {
        assert!(
            !text.contains(&segment),
            "stderr leaks segment {segment:?} of {}: {text}",
            path.display()
        );
    }
}

/// One child's world: a scratch root that the child's HOME and XDG_DATA_HOME point at, and,
/// for a case that writes through the process-wide catalog seam (T8), the serial lock. Dropping
/// a locked case resets the seam, deletes the scratch root and the control socket, then releases
/// the lock; dropping an unlocked case (T13, T14) never touches the seam, since a reset from an
/// unlocked test could race a locked one.
struct BinaryCase {
    root: PathBuf,
    socket: String,
    serial: Option<MutexGuard<'static, ()>>,
}

impl BinaryCase {
    /// Take the serial lock and make an empty scratch root, for a case that writes the catalog
    /// seam.
    fn new(tag: &str) -> Self {
        Self::scratch(tag, Some(serial::global_lock()))
    }

    /// Make an empty scratch root without the serial lock, for a case that never writes the
    /// catalog seam.
    fn unlocked(tag: &str) -> Self {
        Self::scratch(tag, None)
    }

    fn scratch(tag: &str, serial: Option<MutexGuard<'static, ()>>) -> Self {
        let root = std::env::temp_dir()
            .join(format!("moot-mgr-fatal-binary-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).expect("create the scratch root");
        let socket = common::control_socket_path(tag);
        BinaryCase { root, socket, serial }
    }

    /// The child's XDG_DATA_HOME. The child resolves its configuration directory (stats store,
    /// catalog, port file, identity folder) as `<XDG_DATA_HOME>/mootx01`.
    fn data_home(&self) -> PathBuf {
        self.root.join("data")
    }

    /// The estates directory, under the folder with spaces. Not created here.
    fn estates(&self) -> PathBuf {
        self.root.join(SPACED_FOLDER).join("estates")
    }

    /// Write a plaintext default estate into the child's catalog, and put a directory at the
    /// estates directory's key path: a plaintext posture with an unreadable key fails the
    /// start (gate g3 of new_estate_posture_tests.rs). The seam is reset before returning;
    /// the child reads the catalog itself.
    fn write_plaintext_default_over_unreadable_key(&self) {
        let catalog_dir = self.data_home().join("mootx01");
        std::fs::create_dir_all(&catalog_dir).expect("create the catalog directory");
        EstateCatalog::set_configuration_directory_override(Some(catalog_dir));
        let catalog = EstateCatalog::create().expect("create the estate catalog");
        let record = catalog
            .record_named(EstateCatalog::DEFAULT_NAME)
            .expect("the catalog has a record named default");
        let manifest = EstateManifest::new(
            record.name.clone(),
            1,
            EstateFormatVersion::CURRENT,
            EstateManifestEncryption::Plaintext,
            CREATED,
        );
        EstateCatalog::write_manifest(&manifest, record).expect("write the default manifest");
        EstateCatalog::set_configuration_directory_override(None);
        let key = install_key_path(&self.estates());
        std::fs::create_dir_all(&key).expect("a directory at the key path");
        std::fs::write(key.join("marker"), b"keep").expect("a marker inside");
    }

    /// The binary with a cleared environment pointing HOME (the default key backup) and
    /// XDG_DATA_HOME at the scratch root.
    fn command(&self) -> Command {
        let mut command = Command::new(env!("CARGO_BIN_EXE_moot-mgr"));
        command
            .env_clear()
            .env("PATH", std::env::var_os("PATH").unwrap_or_default())
            .env("HOME", &self.root)
            .env("XDG_DATA_HOME", self.data_home());
        command
    }
}

impl Drop for BinaryCase {
    fn drop(&mut self) {
        if self.serial.is_some() {
            EstateCatalog::set_configuration_directory_override(None);
        }
        let _ = std::fs::remove_file(&self.socket);
        let _ = std::fs::remove_dir_all(&self.root);
    }
}

/// T8: the built binary's `serve` over an estates directory whose path has spaces, with the
/// key unreadable, exits 1 and prints one fatal line on stderr with the path redacted. The
/// start fails at the key step, before any port is bound.
///
/// Time: it can wait on the serial lock for the tests ahead of it in one `cargo test`
/// process, and it spawns one process that exits at the key step.
#[test]
fn fatal_line_t8_serve_binary_prints_redacted_line() {
    let case = BinaryCase::new("t8");
    case.write_plaintext_default_over_unreadable_key();

    let output = case
        .command()
        .arg("serve")
        .env("MOOT_MGR_ESTATES_DIR", case.estates())
        .env("MOOT_MGR_CONTROL_SOCKET", &case.socket)
        .env("MOOT_MGR_CONTROL_TOKEN", TOKEN)
        .env("MOOT_MGR_HTTP_PORT", "0")
        .output()
        .expect("spawn the moot-mgr binary");

    let stderr = String::from_utf8_lossy(&output.stderr);
    assert_eq!(output.status.code(), Some(1), "serve over an unreadable key exits 1: {stderr}");
    let line = stderr
        .lines()
        .find(|l| l.starts_with(SERVE_PREFIX))
        .unwrap_or_else(|| panic!("no fatal line on stderr: {stderr}"));
    assert!(line.contains(REDACTED), "the estates path is redacted: {line}");
    assert_no_segment(&stderr, &case.estates());
    assert_no_segment(&stderr, &case.root);
}

mod contract_coverage {
    use super::*;

    /// An unopenable one-shot store yields one path-safe fatal line and exit 1
    /// (MOOT_MGR_SPEC:318-322; MOOT_MGR_INTERFACE:585).
    #[test]
    fn fatal_line_t14_one_shot_store_open_line_redacted() {
        let case = BinaryCase::unlocked("t14");
        let blocked = case.root.join("Quill Harbor Vault");
        std::fs::write(&blocked, b"not a directory").unwrap();
        let output = case.command().arg("status").env("XDG_DATA_HOME", &blocked).output().unwrap();
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert_eq!(output.status.code(), Some(1), "stderr: {stderr}");
        let lines: Vec<_> = stderr.lines().collect();
        assert_eq!(lines.len(), 1, "stderr: {stderr}");
        assert!(lines[0].starts_with("moot-mgr: cannot open store: "), "stderr: {stderr}");
        assert_no_segment(&stderr, &blocked);
    }
}

/// T13: a one-shot command run with an environment variable whose value is not valid UTF-8
/// does not panic. A panic in the config reader printed the raw value to stderr and exited 101
/// without a fatal line. The variable is one moot-mgr never reads: any variable in the
/// environment is enough. The store resolves under the scratch root (XDG_DATA_HOME).
#[test]
fn fatal_line_t13_non_utf8_env_does_not_panic() {
    let case = BinaryCase::unlocked("t13");
    // 0xFF never appears in UTF-8.
    let invalid = OsStr::from_bytes(b"Quill\xFF Junk Value");

    let output = case
        .command()
        .arg("status")
        .env("MOOT_MGR_FATAL_LINE_NON_UTF8", invalid)
        .output()
        .expect("spawn the moot-mgr binary");

    let stderr = String::from_utf8_lossy(&output.stderr);
    assert_ne!(
        output.status.code(),
        Some(PANIC_EXIT_CODE),
        "a non-UTF-8 environment variable must not panic the binary: {stderr}"
    );
    assert!(!stderr.contains("panicked"), "the binary panicked: {stderr}");
}
