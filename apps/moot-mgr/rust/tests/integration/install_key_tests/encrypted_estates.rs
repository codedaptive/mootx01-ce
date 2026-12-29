// Test file: over 150 lines, under the 300-line limit for test files (small-files rule 4).
// R-78: a start with no key over an encrypted estate (a manifest, or a provisioned
// `.sqlite`) refuses with the create's own text and writes nothing.

use std::path::{Path, PathBuf};

use moot_mgr::admin_payloads::EstateAdminRequest;
use moot_mgr::manager::ManagerError;
use moot_mgr::resident_host::ResidentHost;

use super::support::{
    backup_folder, cfg, make_admin_ephemeral, only_record, record_files, scratch, NOW,
};

/// R-78 (MOOT_MGR_SPEC §12, Start order), through the real start: a directory that holds an encrypted estate and
/// no install key gets no new key. The load is unrecoverable and nothing is at
/// the key path, so the start calls the create. The create refuses on the
/// estate's manifest before it writes anything, and the start reports the
/// create's own text. That text names the key path, the backup record and the
/// estate, and it is not the "already exists" refusal, which would send the user
/// looking for a key that is not there. Nothing is written: no key file, no
/// backup folder, no backup record, and the manifest keeps its bytes.
#[test]
fn start_with_no_key_over_existing_encrypted_estates_refuses() {
    let dir = scratch("encrypted");
    let config = cfg(&dir, "encrypted");
    let estates = PathBuf::from(&config.estates_directory);
    std::fs::create_dir_all(&estates).unwrap();
    let manifest = estates.join("estate.json");
    let manifest_bytes = r#"{"fileVersion":1,"name":"default","schemaVersion":1,"formatVersion":{"major":1,"minor":8},"encryption":"encrypted","created":"2026-10-17T00:00:00Z"}"#;
    std::fs::write(&manifest, manifest_bytes).unwrap();
    let key_path = persistence_kit::install_key_path(&estates);
    let folder = backup_folder(&config);
    let backup = config.install_key_backup.clone().expect("the memberwise config names a backup");

    // The create's own refusal, made directly, is the text the start must report.
    // It writes nothing, so the start below sees the same directory. Its text
    // carries the backup record's full location, which the start must also carry.
    let expected = match persistence_kit::create_install_key(&estates, &backup) {
        Err(e) => e.to_string(),
        Ok(_) => panic!("create_install_key returned a key over an encrypted estate"),
    };

    let mut host = ResidentHost::new(config.clone(), NOW);
    let err = host.start().expect_err("an encrypted estate with no key must stop the start");
    let reason = match &err {
        ManagerError::Storage { reason } => reason.clone(),
        other => panic!("expected a Storage error, got {other:?}"),
    };
    assert_eq!(reason, expected, "the start reports the create's own text");
    assert!(reason.contains(&key_path.display().to_string()), "the key path: {reason}");
    assert!(
        reason.contains(&folder.display().to_string()),
        "the backup record lives in the backup folder: {reason}"
    );
    assert!(reason.contains("estate.json"), "the estate is named: {reason}");
    assert!(reason.contains("is an encrypted estate"), "{reason}");
    assert!(reason.contains("Restore db.key"), "the fix-it text: {reason}");
    assert!(!reason.contains("already exists"), "{reason}");

    assert_eq!(
        std::fs::symlink_metadata(&key_path).err().map(|e| e.kind()),
        Some(std::io::ErrorKind::NotFound),
        "no key file may be made over an encrypted estate"
    );
    assert_eq!(
        std::fs::symlink_metadata(&folder).err().map(|e| e.kind()),
        Some(std::io::ErrorKind::NotFound),
        "the refusal leaves no backup folder behind"
    );
    assert!(record_files(&folder).is_empty(), "the refusal writes no backup record");
    assert_eq!(
        std::fs::read(&manifest).unwrap(),
        manifest_bytes.as_bytes(),
        "the estate manifest keeps its bytes"
    );
    let names: Vec<std::ffi::OsString> = std::fs::read_dir(&estates)
        .unwrap()
        .map(|e| e.unwrap().file_name())
        .collect();
    assert_eq!(names, vec![std::ffi::OsString::from("estate.json")], "no entry is added");
    let _ = std::fs::remove_dir_all(&dir);
}

/// R-78 (MOOT_MGR_SPEC §12, Start order) for the estate moot-mgr actually keeps. moot-mgr's estates directory
/// holds whole-file encrypted `<uuid>.sqlite` estates and never an `estate.json`
/// manifest, so this is the case a user meets: a host that lost its key file and
/// its backup record over estates it had already created. The estate comes from
/// the real lifecycle. A first start creates the key, an estate is provisioned
/// through the host's admin handle (written encrypted under that key), the host
/// stops, and the key file and backup record are removed. The second start finds
/// the load unrecoverable and nothing at the key path, calls the create, and the
/// create refuses on the `.sqlite` it classifies as ciphertext. The start reports
/// the create's own text, names the estate file, and writes nothing.
#[test]
fn start_with_no_key_over_an_encrypted_sqlite_estate_refuses() {
    let dir = scratch("esql");
    let config = cfg(&dir, "esql");
    let estates = PathBuf::from(&config.estates_directory);
    let key_path = persistence_kit::install_key_path(&estates);
    let folder = backup_folder(&config);
    let backup = config.install_key_backup.clone().expect("the memberwise config names a backup");

    // First start: no key anywhere, so the host makes the first key and serves.
    let mut first = ResidentHost::new(config.clone(), NOW);
    first.start().expect("a fresh estates directory gets its first key");
    let request = EstateAdminRequest {
        estate_name: "KeptEncrypted".to_string(),
        kind: "LocusOnly".to_string(),
        backend: "SQLite".to_string(),
        zoom_window_low: 1,
        zoom_window_high: 10,
        framework_profile: "KnowledgeWork".to_string(),
        sync_mode: "None".to_string(),
        owner: "install-key-tests".to_string(),
    };
    make_admin_ephemeral(&first.admin_handle(), Path::new(&dir));
    first
        .admin_handle()
        .lock()
        .unwrap()
        .provision(&request, NOW as i64)
        .expect("provision a SQLite estate under the host's key");
    first.stop();
    // The host owns the open estate connections; dropping it closes them, so the
    // file read below is the settled estate and nothing writes it again.
    drop(first);

    // A provisioned estate leaves `<uuid>.sqlite` and any sibling databases,
    // such as `<uuid>.queue.sqlite`, in the estates directory. Every one is whole-file
    // encrypted under the shared key. EstateEncryption classifies a file as
    // ciphertext when it has bytes that are not the plaintext SQLite header;
    // PersistenceKit does not re-export that classifier, so the test states the
    // same two facts for each file. The create names the lowest by raw name
    // bytes, which is the first after sorting.
    let mut sqlite_files: Vec<PathBuf> = std::fs::read_dir(&estates)
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| p.extension().is_some_and(|x| x == "sqlite"))
        .collect();
    sqlite_files.sort();
    assert!(!sqlite_files.is_empty(), "the provisioned estate left a .sqlite file");
    let before: Vec<(PathBuf, Vec<u8>)> = sqlite_files
        .iter()
        .map(|p| (p.clone(), std::fs::read(p).unwrap()))
        .collect();
    for (path, bytes) in &before {
        assert!(bytes.len() >= 16, "{} holds data", path.display());
        assert_ne!(
            &bytes[..16],
            b"SQLite format 3\0",
            "{} is encrypted, not plaintext",
            path.display()
        );
    }
    let sqlite_name = sqlite_files[0].file_name().unwrap().to_string_lossy().into_owned();

    // Lose the key file and the backup record, as a wiped home would.
    std::fs::remove_file(&key_path).unwrap();
    std::fs::remove_file(only_record(&folder)).unwrap();

    // The create's own refusal, made directly, is the text the start must report.
    // It writes nothing, so the start below sees the same directory.
    let expected = match persistence_kit::create_install_key(&estates, &backup) {
        Err(e) => e.to_string(),
        Ok(_) => panic!("create_install_key returned a key over an encrypted estate"),
    };

    let mut host = ResidentHost::new(config.clone(), NOW);
    let err = host.start().expect_err("an encrypted estate with no key must stop the start");
    let reason = match &err {
        ManagerError::Storage { reason } => reason.clone(),
        other => panic!("expected a Storage error, got {other:?}"),
    };
    assert_eq!(reason, expected, "the start reports the create's own text");
    assert!(reason.contains(&key_path.display().to_string()), "the key path: {reason}");
    assert!(
        reason.contains(&folder.display().to_string()),
        "the backup record lives in the backup folder: {reason}"
    );
    assert!(reason.contains(&sqlite_name), "the estate file is named: {reason}");
    assert!(reason.contains("is an encrypted estate"), "{reason}");
    assert!(!reason.contains("already exists"), "{reason}");

    assert_eq!(
        std::fs::symlink_metadata(&key_path).err().map(|e| e.kind()),
        Some(std::io::ErrorKind::NotFound),
        "no key file may be made over an encrypted estate"
    );
    assert!(record_files(&folder).is_empty(), "the refusal writes no backup record");
    for (path, bytes) in &before {
        assert_eq!(
            &std::fs::read(path).unwrap(),
            bytes,
            "{} keeps its bytes",
            path.display()
        );
    }
    let _ = std::fs::remove_dir_all(&dir);
}
