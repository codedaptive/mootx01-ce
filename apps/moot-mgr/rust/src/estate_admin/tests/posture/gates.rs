// codechi:test rit
// Gates a, c1, c2, c4, e and f of the new-estate posture at storage construction.

use genius_locus_kit::estate_catalog::EstateCatalog;
use persistence_kit::storage::{BackendConfiguration, EstateConfiguration};
use persistence_kit::{install_key_path, EncryptionMode, EstateEncryptionConfig, SqliteStorage};

use super::support::{
    assert_ciphertext, assert_makes_ciphertext, assert_plaintext, broken_custody_in_memory,
    estate_file, make_sqlite_storage, open_plaintext, read_bytes, write_default_estate, Case,
    CatalogState, HOST_NOW,
};
use crate::resident_host::ResidentHost;
use crate::{NewEstatePosture, NewEstatePostureSource};

#[test]
fn make_storage_off_leaves_planted_directory_key_untouched() {
    let case = Case::new("off-key");
    write_default_estate(CatalogState::Off);
    let estates = case.estates();
    std::fs::create_dir_all(&estates).expect("create estates directory");
    let key_path = install_key_path(&estates);
    std::fs::write(&key_path, b"not a usable key").expect("plant key");
    let before = read_bytes(&key_path);
    let admin = case.admin(NewEstatePostureSource::DefaultEstate);
    let (uuid, store, storage) = make_sqlite_storage(&admin, &estates);
    let encryption = &storage.configuration().encryption_config;
    assert_eq!(encryption.mode, EncryptionMode::Off);
    drop(store);
    drop(storage);
    drop(admin);
    assert_plaintext(&estate_file(&estates, &uuid));
    assert_eq!(read_bytes(&key_path), before);
    assert!(!case.backup().exists());
}

#[test]
fn make_storage_off_opens_plaintext_without_directory_key() {
    let case = Case::new("off-storage");
    write_default_estate(CatalogState::Off);
    let estates = case.estates();
    let admin = case.admin(NewEstatePostureSource::DefaultEstate);
    let (uuid, store, storage) = make_sqlite_storage(&admin, &estates);
    let encryption = &storage.configuration().encryption_config;
    assert_eq!(encryption.mode, EncryptionMode::Off);
    assert_eq!(encryption.key_identifier, None);
    drop(store);
    drop(storage);
    drop(admin);
    let path = estate_file(&estates, &uuid);
    assert_plaintext(&path);
    super::support::assert_no_directory_key(&estates);
    let mut config = EstateConfiguration::new(
        uuid::Uuid::parse_str(&uuid).expect("estate id is a uuid"),
        BackendConfiguration::Sqlite {
            path: path.to_string_lossy().into_owned(),
            busy_timeout_secs: 5.0,
        },
    );
    config.encryption_config = EstateEncryptionConfig::off();
    drop(SqliteStorage::new(config).expect("reopen off estate"));
    super::support::assert_no_directory_key(&estates);
}

/// Gate a, the `encrypted` source. The result is the same, whatever the catalog says.
#[test]
fn gate_a_encrypted_posture_writes_ciphertext_encrypted_source() {
    let case = Case::new("a-source");
    write_default_estate(CatalogState::Encrypted);
    let admin = case.admin(NewEstatePostureSource::Encrypted);
    assert_makes_ciphertext(&case, &admin);
}

/// Gate c1, no catalog file at all. Resolving the posture does not create the catalog, and the
/// estate is ciphertext.
#[test]
fn gate_c1_no_catalog_writes_ciphertext() {
    let case = Case::new("c1");
    assert!(
        matches!(NewEstatePostureSource::DefaultEstate.resolve(), NewEstatePosture::Encrypted),
        "no catalog file gives encrypted"
    );
    assert!(
        !case.root.join(EstateCatalog::FILE_NAME).exists(),
        "resolving the posture never creates the catalog"
    );
    let admin = case.admin(NewEstatePostureSource::DefaultEstate);
    assert_makes_ciphertext(&case, &admin);
}

/// Gate c2, a catalog whose default estate has no estate.json. The estate is ciphertext.
#[test]
fn gate_c2_catalog_without_manifest_writes_ciphertext() {
    let case = Case::new("c2");
    write_default_estate(CatalogState::NoManifest);
    let admin = case.admin(NewEstatePostureSource::DefaultEstate);
    assert_makes_ciphertext(&case, &admin);
}

/// Gate c4, a plaintext manifest read under the `encrypted` source. The source reads nothing, so
/// the estate is ciphertext.
#[test]
fn gate_c4_plaintext_manifest_under_encrypted_source_writes_ciphertext() {
    let case = Case::new("c4");
    write_default_estate(CatalogState::Plaintext);
    let admin = case.admin(NewEstatePostureSource::Encrypted);
    assert_makes_ciphertext(&case, &admin);
}

/// Gate e, plaintext storage in the estates directory. A host start with the encrypted
/// posture and encrypted storage construction leave that file byte-identical, and the file
/// still opens as plaintext.
#[test]
fn gate_e_existing_plaintext_estate_is_untouched() {
    let case = Case::new("e");
    write_default_estate(CatalogState::Plaintext);
    let estates = case.estates();
    let plain_admin = case.admin(NewEstatePostureSource::DefaultEstate);
    let (plain_uuid, store, storage) = make_sqlite_storage(&plain_admin, &estates);
    drop(store);
    drop(storage);
    drop(plain_admin);
    let plain_file = estate_file(&estates, &plain_uuid);
    assert_plaintext(&plain_file);
    let plain_bytes = read_bytes(&plain_file);

    let mut host = ResidentHost::new(case.host_config(NewEstatePostureSource::Encrypted), HOST_NOW);
    host.start().expect("the encrypted posture starts over an existing plaintext estate");
    host.stop();
    drop(host);

    let admin = case.admin(NewEstatePostureSource::Encrypted);
    let (encrypted_uuid, store, storage) = make_sqlite_storage(&admin, &estates);
    drop(store);
    drop(storage);
    drop(admin);

    assert_eq!(read_bytes(&plain_file), plain_bytes, "the existing plaintext estate keeps its bytes");
    assert_ciphertext(&estate_file(&estates, &encrypted_uuid));
    drop(open_plaintext(&estates, &plain_uuid));
}

// Gate f runs one test per case, the twins of the three cases of the parameterised Swift
// `gateFInMemoryIgnoresBrokenCustody(scenario:)`: the Swift name in snake_case, then the case.

#[test]
fn gate_f_in_memory_ignores_broken_custody_plaintext_default() {
    broken_custody_in_memory("f-plain", CatalogState::Plaintext, NewEstatePostureSource::DefaultEstate);
}

/// Gate f, encrypted default under the default source. An SQLite estate would be refused here
/// (EstateKeyUnavailable, gate d1).
#[test]
fn gate_f_in_memory_ignores_broken_custody_encrypted_default() {
    broken_custody_in_memory("f-enc", CatalogState::Encrypted, NewEstatePostureSource::DefaultEstate);
}

/// Gate f, encrypted source. An SQLite estate would be refused here (EstateKeyUnavailable).
#[test]
fn gate_f_in_memory_ignores_broken_custody_encrypted_source() {
    broken_custody_in_memory("f-source", CatalogState::Encrypted, NewEstatePostureSource::Encrypted);
}
