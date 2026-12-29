// codechi:test rit
//! commands/preference/tests/estate_path.rs — estate resolution and provisioning: a `set` on an
//! absent path provisions the estate, a missing encrypted estate needs a backup location, and an
//! invalid `set` creates nothing.

use std::process::ExitCode;

use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_sqlite::SqliteDrawerStore;

use crate::cli::PreferenceCommand;
use crate::commands::preference::apply::apply;
use crate::commands::preference::estate_path::{estate_path as resolve_estate_path, provision_if_missing};
use crate::commands::preference::open_estate::open_estate;
use crate::commands::preference::operation::Operation;
use crate::commands::preference::run;
use crate::exit;

use crate::test_support::ConfigurationOverrideReset;

#[test]
fn set_on_absent_path_provisions_and_persists_after_reopen() {
    use genius_locus_kit::{EstateCatalog, EstateRecord, EstateRecordKind, EstateBackend};
    use genius_locus_kit::estate_format::{EstateFormatStore, EstateFormatVersion};
    let _guard = crate::core::estate_adoption::CONFIGURATION_TEST_LOCK
        .lock().unwrap_or_else(|p| p.into_inner());
    let root = tempfile::tempdir().unwrap();
    EstateCatalog::set_configuration_directory_override(Some(root.path().join("config")));
    let _reset = ConfigurationOverrideReset;
    let dir = root.path().join("nested/p1");
    let db = dir.to_string_lossy().into_owned();
    assert_eq!(run(PreferenceCommand::Set {
        key: "fact_extraction".into(), value: "off".into(), db: Some(db.clone()),
    }), ExitCode::SUCCESS);
    let record = EstateRecord::with("p1", &dir, EstateRecordKind::Transient, EstateBackend::Sqlite);
    assert!(record.database_path().is_file());
    let manifest = EstateCatalog::read_manifest(&record).unwrap();
    assert_eq!(manifest.format_version, EstateFormatVersion::CURRENT);
    assert!(EstateCatalog::open().unwrap().record_named("p1").is_none());
    assert!(!dir.join(persistence_kit::INSTALL_KEY_FILE).exists());
    let path = resolve_estate_path("preference", Some(&db)).unwrap().path;
    let estate = open_estate(&path).unwrap();
    assert_eq!(apply(&Operation::Get { key: "fact_extraction".into() },
        &estate.coordinator, &estate.handle).unwrap(), "off\n");
    let store = SqliteDrawerStore::from_path(&path.to_string_lossy(), 0, None, 5.0).unwrap();
    assert_eq!(EstateFormatStore::new(store.storage().unwrap()).read_if_present().unwrap(),
        Some(EstateFormatVersion::CURRENT));
}

/// A missing plaintext estate is provisioned with no backup location, so a
/// location that cannot be resolved (K-9, as with an unset HOME) does not
/// stop it. A missing encrypted estate does need the location, and an
/// unresolvable one refuses it before the estate directory is made.
#[test]
fn a_missing_estate_resolves_a_backup_location_only_when_encrypted() {
    use genius_locus_kit::{EstateBackend, EstateCatalog, EstateRecord, EstateRecordKind};
    let _guard = crate::core::estate_adoption::CONFIGURATION_TEST_LOCK
        .lock().unwrap_or_else(|p| p.into_inner());
    let root = tempfile::tempdir().unwrap();
    EstateCatalog::set_configuration_directory_override(Some(root.path().join("config")));
    let _reset = ConfigurationOverrideReset;
    let no_location = || -> Result<persistence_kit::InstallKeyBackup, String> {
        Err("HOME is not set".to_string())
    };

    let plain = EstateRecord::with("plain", root.path().join("plain"), EstateRecordKind::Transient, EstateBackend::Sqlite);
    provision_if_missing(&plain, true, 0, no_location).unwrap();
    assert!(plain.database_path().is_file(), "the plaintext estate is provisioned");

    let encrypted_dir = root.path().join("encrypted");
    let encrypted = EstateRecord::with("encrypted", &encrypted_dir, EstateRecordKind::Transient, EstateBackend::Sqlite);
    let err = provision_if_missing(&encrypted, false, 0, no_location).unwrap_err();
    assert!(err.contains("HOME is not set"), "{err}");
    assert!(!encrypted_dir.exists(), "no estate directory is made");
}

#[test]
fn invalid_set_does_not_create_an_estate() {
    use genius_locus_kit::EstateCatalog;
    let _guard = crate::core::estate_adoption::CONFIGURATION_TEST_LOCK
        .lock().unwrap_or_else(|p| p.into_inner());
    let root = tempfile::tempdir().unwrap();
    EstateCatalog::set_configuration_directory_override(Some(root.path().join("config")));
    let _reset = ConfigurationOverrideReset;
    let directory = root.path().join("missing/estate");
    assert_eq!(run(PreferenceCommand::Set {
        key: "not_a_preference".into(), value: "off".into(),
        db: Some(directory.to_string_lossy().into_owned()),
    }), ExitCode::from(exit::FAILURE));
    assert!(!directory.exists());
}
