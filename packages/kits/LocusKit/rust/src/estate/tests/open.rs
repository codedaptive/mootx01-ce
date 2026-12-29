// codechi:test zit
use super::support::FakeStore;
use crate::drawer_store::DrawerStore;
use crate::estate::{Estate, EXPECTED_BITMAP_LAYOUT_VERSION};
use crate::estate_types::{EstateError, OwnerCredentials};
use std::sync::Arc;

/// The expected bitmap layout version is the value the spec fixes;
/// changing it is a coordinated cross-leg event.
#[test]
fn expected_bitmap_layout_version_matches_spec() {
    assert_eq!(EXPECTED_BITMAP_LAYOUT_VERSION, "v1.0");
}

/// Open succeeds when the manifest's bitmap layout version matches
/// the kit's expected value and the estate_uuid parses.
#[test]
fn open_succeeds_on_matching_layout() {
    let store = Arc::new(FakeStore::new(
        "v1.0",
        "11111111-1111-1111-1111-111111111111",
    ));
    let estate = Estate::open(store, OwnerCredentials::new("alice@icloud.com")).unwrap();
    assert_eq!(
        estate.estate_uuid().to_string(),
        "11111111-1111-1111-1111-111111111111"
    );
}

/// Open refuses an empty owner identifier before touching the store.
#[test]
fn open_rejects_empty_owner_identifier() {
    let store = Arc::new(FakeStore::new(
        "v1.0",
        "11111111-1111-1111-1111-111111111111",
    ));
    let err = Estate::open(store, OwnerCredentials::new("")).unwrap_err();
    assert_eq!(err, EstateError::EmptyOwnerIdentifier);
}

/// A mismatched bitmap layout version surfaces as
/// `ManifestMismatch` so callers can route to a migration path.
#[test]
fn open_rejects_mismatched_bitmap_layout_version() {
    let store = Arc::new(FakeStore::new(
        "v0.99",
        "11111111-1111-1111-1111-111111111111",
    ));
    let err = Estate::open(store, OwnerCredentials::new("alice")).unwrap_err();
    match err {
        EstateError::ManifestMismatch {
            key,
            found,
            expected,
        } => {
            assert_eq!(key, "bitmap_layout_version");
            assert_eq!(found, "v0.99");
            assert_eq!(expected, "v1.0");
        }
        other => panic!("expected ManifestMismatch, got {:?}", other),
    }
}

/// An unparseable `estate_uuid` surfaces as `ManifestMismatch` with
/// the key `estate_uuid` so the caller can re-key the row.
#[test]
fn open_rejects_invalid_estate_uuid() {
    let store = Arc::new(FakeStore::new("v1.0", "not-a-uuid"));
    let err = Estate::open(store, OwnerCredentials::new("alice")).unwrap_err();
    match err {
        EstateError::ManifestMismatch { key, found, .. } => {
            assert_eq!(key, "estate_uuid");
            assert_eq!(found, "not-a-uuid");
        }
        other => panic!("expected ManifestMismatch on estate_uuid, got {:?}", other),
    }
}

/// Substrate read failure surfaces as `SubstrateUnavailable`.
#[test]
fn open_surfaces_substrate_failure() {
    let mut s = FakeStore::new("v1.0", "11111111-1111-1111-1111-111111111111");
    s.fail_read = true;
    let store: Arc<dyn DrawerStore> = Arc::new(s);
    let err = Estate::open(store, OwnerCredentials::new("alice")).unwrap_err();
    match err {
        EstateError::SubstrateUnavailable(msg) => {
            assert!(msg.contains("disk full"));
        }
        other => panic!("expected SubstrateUnavailable, got {:?}", other),
    }
}
