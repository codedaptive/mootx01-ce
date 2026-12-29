// codechi:test rit
// S-222 at storage construction: the record named `default` decides, not the active estate.

use genius_locus_kit::estate_catalog::EstateManifestEncryption;

use super::support::{
    assert_makes_ciphertext, assert_no_directory_key, assert_plaintext, estate_file,
    make_sqlite_storage, write_catalog_with_other_estate_active, Case,
};
use crate::NewEstatePostureSource;

/// An encrypted `default` and a plaintext active `other` produce ciphertext storage
/// under the directory key.
#[test]
fn encrypted_default_wins_over_plaintext_active_provision() {
    let case = Case::new("pv-named-enc");
    write_catalog_with_other_estate_active(
        Some(EstateManifestEncryption::Encrypted),
        EstateManifestEncryption::Plaintext,
    );
    let admin = case.admin(NewEstatePostureSource::DefaultEstate);
    assert_makes_ciphertext(&case, &admin);
}

/// A plaintext `default` and an encrypted active `other` produce plaintext storage
/// without creating a key.
#[test]
fn plaintext_default_wins_over_encrypted_active_provision() {
    let case = Case::new("pv-named-plain");
    write_catalog_with_other_estate_active(
        Some(EstateManifestEncryption::Plaintext),
        EstateManifestEncryption::Encrypted,
    );
    let estates = case.estates();
    let admin = case.admin(NewEstatePostureSource::DefaultEstate);
    let (uuid, store, storage) = make_sqlite_storage(&admin, &estates);
    drop(store);
    drop(storage);
    drop(admin);
    assert_plaintext(&estate_file(&estates, &uuid));
    assert_no_directory_key(&estates);
}

#[test]
fn off_default_wins_over_encrypted_active_provision() {
    let case = Case::new("pv-named-off");
    write_catalog_with_other_estate_active(
        Some(EstateManifestEncryption::Off),
        EstateManifestEncryption::Encrypted,
    );
    let estates = case.estates();
    let admin = case.admin(NewEstatePostureSource::DefaultEstate);
    let (uuid, store, storage) = make_sqlite_storage(&admin, &estates);
    drop(store);
    drop(storage);
    drop(admin);
    assert_plaintext(&estate_file(&estates, &uuid));
    assert_no_directory_key(&estates);
}

/// SQLite storage construction with no record named `default` and a plaintext `other` active: a
/// ciphertext estate under the directory key.
#[test]
fn no_default_record_resolves_encrypted_provision() {
    let case = Case::new("pv-named-none");
    write_catalog_with_other_estate_active(None, EstateManifestEncryption::Plaintext);
    let admin = case.admin(NewEstatePostureSource::DefaultEstate);
    assert_makes_ciphertext(&case, &admin);
}
