// codechi:test zit
use super::support::{manifest_template, FakeStore};
use crate::drawer_store::DrawerStore;
use crate::estate::Estate;
use crate::estate_types::{EstateError, OwnerCredentials};
use crate::manifest::ManifestValues;
use std::sync::Arc;

/// Create stamps the owner identifier into the manifest.
#[test]
fn create_stamps_owner_identifier() {
    let store = Arc::new(FakeStore::new(
        "v1.0",
        "22222222-2222-2222-2222-222222222222",
    ));
    let _ = Estate::create(
        store.clone(),
        OwnerCredentials::new("alice@icloud.com"),
        None,
    )
    .unwrap();
    let manifest = store.read_manifest().unwrap();
    assert_eq!(manifest.owner_identifier, "alice@icloud.com");
}

/// Create with a non-empty `estate_name` in initial values stamps
/// the name; empty names leave the default in place.
#[test]
fn create_stamps_estate_name_when_supplied() {
    let store = Arc::new(FakeStore::new(
        "v1.0",
        "22222222-2222-2222-2222-222222222222",
    ));
    let initial = ManifestValues {
        estate_name: "alice-research".to_string(),
        ..manifest_template()
    };
    let _ = Estate::create(
        store.clone(),
        OwnerCredentials::new("alice@icloud.com"),
        Some(&initial),
    )
    .unwrap();
    let manifest = store.read_manifest().unwrap();
    assert_eq!(manifest.estate_name, "alice-research");
}

/// Create rejects an empty owner identifier before touching the store.
#[test]
fn create_rejects_empty_owner_identifier() {
    let store = Arc::new(FakeStore::new(
        "v1.0",
        "22222222-2222-2222-2222-222222222222",
    ));
    let err = Estate::create(store, OwnerCredentials::new(""), None).unwrap_err();
    assert_eq!(err, EstateError::EmptyOwnerIdentifier);
}

/// Close is a no-op semantic hook today; verify it returns Ok.
#[test]
fn close_is_no_op() {
    let store = Arc::new(FakeStore::new(
        "v1.0",
        "33333333-3333-3333-3333-333333333333",
    ));
    let estate = Estate::open(store, OwnerCredentials::new("alice")).unwrap();
    assert!(estate.close().is_ok());
}
