// codechi:test zut
use super::{sqlite_estate_configuration, EstateOpening};
use persistence_kit::storage::BackendConfiguration;
use persistence_kit::{EncryptionMode, EstateEncryptionConfig, InstallKeyBackup, ResidencyHint};
use std::path::PathBuf;

#[test]
fn sqlite_estate_configuration_carries_the_open_choices() {
    let backup = InstallKeyBackup::Directory(PathBuf::from("/tmp/key-backup"));
    for (hint, install_key_backup, expected_hint) in [
        (ResidencyHint::DiskBacked, None, ResidencyHint::DiskBacked),
        (ResidencyHint::RamResident, None, ResidencyHint::RamResident),
        (ResidencyHint::DiskBacked, Some(backup.clone()), ResidencyHint::DiskBacked),
    ] {
        let config = sqlite_estate_configuration(
            "/tmp/estate.db", install_key_backup.clone(), hint, EstateEncryptionConfig::plaintext());
        assert_eq!(config.residency_hint, expected_hint, "hint {hint:?}");
        assert_eq!(config.install_key_backup, install_key_backup, "hint {hint:?}");
        match config.backend {
            BackendConfiguration::Sqlite { path, busy_timeout_secs } => {
                assert_eq!(path, "/tmp/estate.db");
                assert_eq!(busy_timeout_secs, 5.0);
            }
            other => panic!("expected a SQLite backend, got {other:?}"),
        }
    }
}

#[test]
fn sqlite_estate_configuration_carries_the_encryption_config() {
    for (name, encryption_config, mode, key_identifier) in [
        ("off", EstateEncryptionConfig::off(), EncryptionMode::Off, None),
        ("plaintext", EstateEncryptionConfig::plaintext(), EncryptionMode::Plaintext, None),
        (
            "full database",
            EstateEncryptionConfig::full_database_with_key(vec![7; 32]),
            EncryptionMode::FullDatabase,
            Some("install-whole-file"),
        ),
    ] {
        let config = sqlite_estate_configuration("/tmp/estate.db", None, ResidencyHint::RamResident, encryption_config);
        assert_eq!(config.encryption_config.mode, mode, "{name}");
        assert_eq!(config.encryption_config.key_identifier.as_deref(), key_identifier, "{name}");
    }
}

#[test]
fn sqlite_estate_configuration_named_openings_are_ram_resident() {
    for (name, opening) in [
        ("REGISTERED", EstateOpening::REGISTERED),
        ("TRANSIENT", EstateOpening::TRANSIENT),
        ("MAINTENANCE", EstateOpening::MAINTENANCE),
    ] {
        assert_eq!(opening.residency_hint, ResidencyHint::RamResident, "{name}");
    }
}
