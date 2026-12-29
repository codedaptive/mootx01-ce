// codechi:test zit
use super::support::FakeStore;
use crate::drawer_store::DrawerStore;
use crate::estate::Estate;
use crate::estate_types::OwnerCredentials;
use crate::manifest::ManifestKey;
use std::sync::Arc;

/// Manifest accessor re-reads through the store each call so
/// post-create overrides surface.
#[test]
fn manifest_accessor_rereads() {
    let store = Arc::new(FakeStore::new(
        "v1.0",
        "44444444-4444-4444-4444-444444444444",
    ));
    let estate = Estate::create(
        store.clone(),
        OwnerCredentials::new("alice@icloud.com"),
        None,
    )
    .unwrap();
    // Stamp a new estate_name through the store and observe via Estate.
    store
        .set_meta(ManifestKey::EstateName.as_str(), "renamed")
        .unwrap();
    let m = estate.manifest().unwrap();
    assert_eq!(m.estate_name, "renamed");
}
