// Rule P read directly: the default source, fail-secure reads, the encrypted source, and the
// S-222 record named `default` against an active `other`.

use genius_locus_kit::estate_catalog::{EstateCatalog, EstateManifestEncryption};
use moot_mgr::{NewEstatePosture, NewEstatePostureSource};

use super::support::{
    write_catalog_with_other_estate_active, write_default_estate, CatalogState, Case,
};

// ─── P: the posture rule, read directly ───

#[test]
fn default_source_resolves_from_default_record_manifest() {
    let _case = Case::new("p-default");
    let source = NewEstatePostureSource::DefaultEstate;

    write_default_estate(CatalogState::Plaintext);
    assert!(
        matches!(source.resolve(), NewEstatePosture::Plaintext),
        "a readable plaintext default manifest gives plaintext"
    );

    write_default_estate(CatalogState::Encrypted);
    assert!(
        matches!(source.resolve(), NewEstatePosture::Encrypted),
        "a readable encrypted default manifest gives encrypted"
    );

    write_default_estate(CatalogState::Off);
    assert_eq!(source.resolve(), NewEstatePosture::Off);
}

/// Fail secure: no catalog file and a default estate with no estate.json each give encrypted,
/// and resolving never creates the catalog file.
#[test]
fn unreadable_posture_resolves_encrypted() {
    let case = Case::new("p-unreadable");
    let source = NewEstatePostureSource::DefaultEstate;

    assert!(
        matches!(source.resolve(), NewEstatePosture::Encrypted),
        "no catalog file gives encrypted"
    );
    assert!(
        !case.root.join(EstateCatalog::FILE_NAME).exists(),
        "resolving the posture never creates the catalog"
    );

    write_default_estate(CatalogState::NoManifest);
    assert!(
        matches!(source.resolve(), NewEstatePosture::Encrypted),
        "a default estate with no estate.json gives encrypted"
    );
    // GeniusLocusKit's estate_catalog tests pin the unknown-key refusal.
}

/// The encrypted source reads nothing, so a readable plaintext manifest does not change its
/// answer.
#[test]
fn encrypted_source_ignores_manifest() {
    let _case = Case::new("p-source");
    write_default_estate(CatalogState::Plaintext);
    assert!(
        matches!(NewEstatePostureSource::Encrypted.resolve(), NewEstatePosture::Encrypted),
        "the encrypted source reads nothing, even a plaintext manifest"
    );
}

// ─── P: the default estate is the record named `default`, not the active one (S-222) ───
//
// Each case puts a second registered estate, `other`, at index zero with the opposite
// declaration, so a posture read from the active record gives the wrong answer. Each Swift
// S-222 test checks both `resolve()` and a SQLite provision. The `_resolve` cases here
// check the source directly; the `_provision` storage cases are in estate_admin::tests::posture.

/// `default` declares encrypted while `other`, declaring plaintext, is active: encrypted.
#[test]
fn encrypted_default_wins_over_plaintext_active_resolve() {
    let _case = Case::new("p-named-enc");
    write_catalog_with_other_estate_active(
        Some(EstateManifestEncryption::Encrypted),
        EstateManifestEncryption::Plaintext,
    );
    assert_eq!(
        NewEstatePostureSource::DefaultEstate.resolve(),
        NewEstatePosture::Encrypted,
        "the record named default declares encrypted; the active plaintext estate must not decide"
    );
}

/// `default` declares plaintext while `other`, declaring encrypted, is active: plaintext.
#[test]
fn plaintext_default_wins_over_encrypted_active_resolve() {
    let _case = Case::new("p-named-plain");
    write_catalog_with_other_estate_active(
        Some(EstateManifestEncryption::Plaintext),
        EstateManifestEncryption::Encrypted,
    );
    assert_eq!(
        NewEstatePostureSource::DefaultEstate.resolve(),
        NewEstatePosture::Plaintext,
        "the record named default declares plaintext; the active encrypted estate must not decide"
    );
}

#[test]
fn off_default_wins_over_encrypted_active_resolve() {
    let _case = Case::new("p-named-off");
    write_catalog_with_other_estate_active(
        Some(EstateManifestEncryption::Off),
        EstateManifestEncryption::Encrypted,
    );
    assert_eq!(NewEstatePostureSource::DefaultEstate.resolve(), NewEstatePosture::Off);
}

/// No record named `default`; the only estate, `other`, declares plaintext: encrypted.
#[test]
fn no_default_record_resolves_encrypted_resolve() {
    let _case = Case::new("p-named-none");
    write_catalog_with_other_estate_active(None, EstateManifestEncryption::Plaintext);
    assert_eq!(
        NewEstatePostureSource::DefaultEstate.resolve(),
        NewEstatePosture::Encrypted,
        "no record named default fails secure; the active plaintext estate must not decide"
    );
}

