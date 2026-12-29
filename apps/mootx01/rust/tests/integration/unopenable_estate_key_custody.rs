//! An unopenable estate fixture must refuse key loading before backup lookup.

extern crate sqlcipher;

#[path = "../support/unopenable_estate.rs"]
mod unopenable_estate;

use persistence_kit::estate_migration::MigrationError;
use persistence_kit::{load_install_key, InstallKeyBackup, INSTALL_KEY_FILE};

#[test]
fn unopenable_estate_refuses_key_loading_before_backup_lookup() {
    let scratch = tempfile::tempdir().unwrap();
    let estate = scratch.path().join("estate");
    let canary = scratch.path().join("canary-backup");
    unopenable_estate::write_unopenable_estate(&estate.join("estate.sqlite"));

    let error = load_install_key(&estate, &InstallKeyBackup::Directory(canary.clone())).unwrap_err();
    assert!(
        matches!(&error, MigrationError::InstallKeyPathOccupied { .. }),
        "expected an occupied install-key path, got {error:?}"
    );
    if let MigrationError::InstallKeyPathOccupied { path, kind } = &error {
        assert_eq!(path, &estate.join(INSTALL_KEY_FILE).display().to_string());
        assert_eq!(kind, "directory");
    }
    assert!(!error.to_string().contains(&canary.display().to_string()));
}
