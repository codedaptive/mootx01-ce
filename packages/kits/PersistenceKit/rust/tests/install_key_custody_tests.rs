// codechi:test rit
//! `ensure_install_key`: the install-key custody guard.

use crate::common;

use common::ScratchDir;
use persistence_kit::{ensure_install_key, InstallKeyBackup, StorageError};
use std::path::{Path, PathBuf};

const ENCRYPTED_MANIFEST: &str = r#"{"encryption":"encrypted"}"#;

fn ciphertext_database() -> Vec<u8> {
    vec![0xA5u8; 4096]
}

fn plaintext_database() -> Vec<u8> {
    let mut bytes = b"SQLite format 3\0".to_vec();
    bytes.resize(4096, 0);
    bytes
}

fn estates_in(scratch: &ScratchDir) -> PathBuf {
    let dir = scratch.path().join("estates");
    std::fs::create_dir(&dir).expect("create estates dir");
    dir
}

fn backup_in(scratch: &ScratchDir) -> InstallKeyBackup {
    InstallKeyBackup::Directory(scratch.path().join("backup"))
}

fn assert_refused(result: Result<Vec<u8>, StorageError>, scratch: &ScratchDir, estates_dir: &Path, estate: &str) {
    let key_path = estates_dir.join("db.key").display().to_string();
    let backup_folder = scratch.path().join("backup").display().to_string();
    match result {
        Err(StorageError::BackendUnavailable { reason }) => {
            let start = format!(
                "the estate key at {key_path} and its backup at {backup_folder}{}",
                std::path::MAIN_SEPARATOR
            );
            let middle = format!(
                " are both missing, and {estate} in the same directory is an encrypted estate. \
                 MOOTx01 will not make a new key: a new key cannot open estates encrypted with the old one. \
                 Nothing was written. Restore db.key (32 bytes, owner-only) to {key_path} from your own copy, \
                 or restore the backup to {backup_folder}"
            );
            assert!(reason.starts_with(&start), "refusal reason start: {reason}");
            assert!(reason.contains(&middle), "refusal reason body: {reason}");
            assert!(reason.ends_with(", then start again."), "refusal reason end: {reason}");
        }
        other => panic!("expected BackendUnavailable refusal naming {estate}, got {other:?}"),
    }
    assert_no_key(estates_dir);
}

fn assert_no_key(estates_dir: &Path) {
    let key = estates_dir.join("db.key");
    assert!(
        std::fs::symlink_metadata(&key).is_err(),
        "a refused call must not write a key, but {key:?} exists"
    );
}

fn write(dir: &Path, name: &str, contents: &[u8]) {
    std::fs::write(dir.join(name), contents).unwrap_or_else(|e| panic!("write {name}: {e}"));
}

#[test]
fn encrypted_manifest_refuses_and_writes_no_key() {
    let scratch = ScratchDir::new("ikc_manifest");
    let dir = estates_in(&scratch);
    write(&dir, "estate.json", ENCRYPTED_MANIFEST.as_bytes());

    assert_refused(ensure_install_key(&dir, &backup_in(&scratch)), &scratch, &dir, "estate.json");
}

/// The pre-mint manifest scan preserves the typed initialization refusal and
/// writes nothing. Twins Swift `loadOrCreateKeyPreservesSQLiteInitialisationRefusal`.
#[cfg(feature = "test-support")]
#[test]
fn ensure_install_key_preserves_sqlite_initialisation_refusal() {
    use persistence_kit::test_support::{with_sqlite_initialize_override, SqliteInitializeOverride};
    use std::sync::Arc;

    let scratch = ScratchDir::new("ikc_initialisation_refusal");
    let dir = estates_in(&scratch);
    let backup = backup_in(&scratch);
    write(&dir, "estate.json", ENCRYPTED_MANIFEST.as_bytes());
    assert_no_key(&dir);
    let seam = Arc::new(SqliteInitializeOverride::new(|| 21));
    assert_eq!(seam.initialiser_runs(), 0);

    assert_eq!(
        with_sqlite_initialize_override(Arc::clone(&seam), || ensure_install_key(&dir, &backup)),
        Err(StorageError::SqliteInitializeFailed { rc: 21 })
    );
    assert_eq!(seam.initialiser_runs(), 1, "the manifest scan must reach the SQLite open");
    assert_eq!(std::fs::read(dir.join("estate.json")).expect("read the manifest"), ENCRYPTED_MANIFEST.as_bytes());
    assert_no_key(&dir);

    let healthy_seam = Arc::new(SqliteInitializeOverride::new(|| 0));
    assert_refused(
        with_sqlite_initialize_override(Arc::clone(&healthy_seam), || ensure_install_key(&dir, &backup)),
        &scratch,
        &dir,
        "estate.json",
    );
    assert_eq!(healthy_seam.initialiser_runs(), 1, "the healthy seam must reach the manifest open");
    assert_eq!(std::fs::read(dir.join("estate.json")).expect("read the manifest"), ENCRYPTED_MANIFEST.as_bytes());
}

#[test]
fn encrypted_sqlite_ciphertext_refuses_and_writes_no_key() {
    let scratch = ScratchDir::new("ikc_ciphertext");
    let dir = estates_in(&scratch);
    write(&dir, "a.sqlite", &ciphertext_database());

    assert_refused(ensure_install_key(&dir, &backup_in(&scratch)), &scratch, &dir, "a.sqlite");
}

#[test]
fn lowest_named_encrypted_estate_is_the_one_reported() {
    let scratch = ScratchDir::new("ikc_lowest");
    let dir = estates_in(&scratch);
    write(&dir, "estate.json", ENCRYPTED_MANIFEST.as_bytes());
    write(&dir, "a.sqlite", &ciphertext_database());

    assert_refused(ensure_install_key(&dir, &backup_in(&scratch)), &scratch, &dir, "a.sqlite");
}

#[test]
fn plaintext_estates_mint_a_key() {
    let scratch = ScratchDir::new("ikc_plaintext");
    let dir = estates_in(&scratch);
    write(&dir, "p.sqlite", &plaintext_database());
    write(&dir, "estate.json", br#"{"encryption":"plaintext"}"#);

    let key = ensure_install_key(&dir, &backup_in(&scratch)).expect("plaintext estates do not block the mint");
    assert_eq!(key.len(), 32, "the minted key is 32 bytes");
    let on_disk = std::fs::read(dir.join("db.key")).expect("db.key was written");
    assert_eq!(on_disk, key, "the returned key is the one on disk");
}

#[test]
fn missing_estates_dir_mints_a_key() {
    let scratch = ScratchDir::new("ikc_missing_dir");
    let dir = scratch.path().join("estates");
    assert!(!dir.exists(), "precondition: the estates directory is absent");

    let key = ensure_install_key(&dir, &backup_in(&scratch)).expect("an absent directory holds no encrypted estate");
    assert_eq!(key.len(), 32, "the minted key is 32 bytes");
    let on_disk = std::fs::read(dir.join("db.key")).expect("db.key was written");
    assert_eq!(on_disk, key, "the returned key is the one on disk");
}

#[test]
fn existing_key_is_returned_beside_an_encrypted_estate() {
    let scratch = ScratchDir::new("ikc_existing_key");
    let dir = estates_in(&scratch);
    let existing: Vec<u8> = (0u8..32).collect();
    write(&dir, "db.key", &existing);
    write(&dir, "estate.json", ENCRYPTED_MANIFEST.as_bytes());

    let key = ensure_install_key(&dir, &backup_in(&scratch)).expect("an existing key is returned");
    assert_eq!(key, existing, "the existing key bytes come back unchanged");
}

#[cfg(unix)]
#[test]
fn unreadable_estates_dir_refuses_as_install_key_unavailable() {
    let scratch = ScratchDir::new("ikc_unreadable");
    let dir = estates_in(&scratch);
    let _restore = RestoreMode { path: dir.clone() };

    set_mode(&dir, 0o000);
    if std::fs::read_dir(&dir).is_ok() {
        eprintln!(
            "unreadable_estates_dir_refuses_as_install_key_unavailable: skipped (the process can list a 0o000 directory, as root can)"
        );
        return;
    }

    let key_path = dir.join("db.key").display().to_string();
    match ensure_install_key(&dir, &backup_in(&scratch)) {
        Err(StorageError::BackendUnavailable { reason }) => {
            assert!(
                reason.starts_with(&format!("install key at {key_path} is unavailable: inspect: ")),
                "the reason must be the unavailable key path, got: {reason}"
            );
        }
        other => panic!("expected BackendUnavailable for an uninspectable key path, got {other:?}"),
    }

    set_mode(&dir, 0o755);
    assert_no_key(&dir);
}

#[cfg(unix)]
struct RestoreMode {
    path: PathBuf,
}

#[cfg(unix)]
impl Drop for RestoreMode {
    fn drop(&mut self) {
        set_mode(&self.path, 0o755);
    }
}

#[cfg(unix)]
fn set_mode(path: &Path, mode: u32) {
    use std::os::unix::fs::PermissionsExt;
    std::fs::set_permissions(path, std::fs::Permissions::from_mode(mode))
        .unwrap_or_else(|e| panic!("chmod {mode:o} {path:?}: {e}"));
}
