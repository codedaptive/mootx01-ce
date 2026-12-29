use super::create_open_config;
use crate::test_scratch::ScratchDir;
use persistence_kit::estate_migration::{detect_estate_file_state, EstateFileState};
use persistence_kit::sqlite::SqliteStorage;
use persistence_kit::{BackendConfiguration, EncryptionMode, EstateConfiguration, EstateEncryptionConfig, InstallKeyBackup, SchemaDeclaration, Storage};

#[test]
fn create_open_config_preserves_or_prepares_the_requested_posture() {
    use EncryptionMode::{FullDatabase, Off, Plaintext};
    let rows = [
        ("encrypted absent", "absent", FullDatabase, false, false, FullDatabase, true, Some(EstateFileState::Ciphertext)),
        ("encrypted empty", "empty", FullDatabase, false, false, FullDatabase, true, None),
        ("plaintext absent with key", "absent", Plaintext, true, false, Off, true, Some(EstateFileState::Plaintext)),
        ("plaintext empty with key", "empty", Plaintext, true, false, Off, true, Some(EstateFileState::Plaintext)),
        ("plaintext absent without key", "absent", Plaintext, false, false, Plaintext, false, None),
        ("encrypted absent with key", "absent", FullDatabase, true, false, FullDatabase, true, None),
        ("off absent with key", "absent", Off, true, false, Off, true, None),
        ("encrypted absent frozen", "absent", FullDatabase, false, true, FullDatabase, false, None),
        ("plaintext header with key", "header", Plaintext, true, false, Plaintext, true, None),
    ];
    let mut failures = Vec::new();
    for (label, file, mode, key_beside, frozen, expected_mode, expected_key, open_state) in rows {
        let result = std::panic::catch_unwind(|| {
            let scratch = ScratchDir::new("create-open-config");
            let directory = scratch.join("estate");
            std::fs::create_dir_all(&directory).unwrap();
            let path = directory.join("estate.sqlite");
            let key_path = directory.join(persistence_kit::INSTALL_KEY_FILE);
            let backup = InstallKeyBackup::Directory(scratch.join("backup"));
            let existing_key = key_beside.then(|| persistence_kit::ensure_install_key(&directory, &backup).unwrap());
            match file {
                "empty" => std::fs::write(&path, b"").unwrap(),
                "header" => std::fs::write(&path, b"SQLite format 3\0").unwrap(),
                _ => (),
            }
            let config = match mode {
                FullDatabase => match &existing_key {
                    Some(key) => EstateEncryptionConfig::full_database_with_key(key.clone()),
                    None => EstateEncryptionConfig::full_database(),
                },
                Plaintext => EstateEncryptionConfig::plaintext(),
                Off => EstateEncryptionConfig::off(),
                _ => unreachable!(),
            };
            let before_entries: std::collections::BTreeSet<_> = std::fs::read_dir(&directory).unwrap()
                .map(|entry| entry.unwrap().file_name()).collect();
            let before_file = std::fs::read(&path).ok();
            let result = create_open_config(&path, config, Some(&backup), frozen).unwrap();
            assert_eq!(result.mode, expected_mode);
            assert_eq!(key_path.exists(), expected_key);
            if let Some(key) = &existing_key {
                assert_eq!(&std::fs::read(&key_path).unwrap(), key);
            }
            if expected_mode == mode && !(mode == FullDatabase && !key_beside && !frozen) {
                let after_entries: std::collections::BTreeSet<_> = std::fs::read_dir(&directory).unwrap()
                    .map(|entry| entry.unwrap().file_name()).collect();
                assert_eq!(after_entries, before_entries);
                assert_eq!(std::fs::read(&path).ok(), before_file);
            }
            if let Some(state) = open_state {
                let open = |encryption_config| -> Result<(), String> {
                    let mut config = EstateConfiguration::new(uuid::Uuid::new_v4(), BackendConfiguration::Sqlite {
                        path: path.to_string_lossy().into_owned(), busy_timeout_secs: 5.0,
                    }).with_install_key_backup(backup.clone());
                    config.encryption_config = encryption_config;
                    let storage = SqliteStorage::new(config).map_err(|error| error.to_string())?;
                    storage.open(&SchemaDeclaration::new("create-open-config", 1, vec![]))
                        .map_err(|error| error.to_string())?;
                    Ok(())
                };
                open(result).unwrap();
                assert_eq!(detect_estate_file_state(&path), state);
                if state == EstateFileState::Ciphertext {
                    let key = persistence_kit::load_install_key(&directory, &backup).unwrap().key;
                    open(EstateEncryptionConfig::full_database_with_key(key.clone())).unwrap();
                    let mut wrong_key = key;
                    wrong_key[0] ^= 1;
                    assert!(open(EstateEncryptionConfig::full_database_with_key(wrong_key)).is_err());
                }
            }
        });
        if let Err(panic) = result {
            let detail = panic.downcast_ref::<String>().map(String::as_str)
                .or_else(|| panic.downcast_ref::<&str>().copied()).unwrap_or("unknown panic");
            failures.push(format!("{label}: {detail}"));
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}
