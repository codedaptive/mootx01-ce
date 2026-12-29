// codechi:test rit
//! The manifest: defaults on first open and across reopen, `set_meta`, and the Estate handshake reading it.
use super::*;

// -----------------------------------------------------------------
// Manifest defaults
// -----------------------------------------------------------------

#[test]
fn manifest_defaults_populated_on_first_open() {
    let store = open_store();
    let m = store.read_manifest().unwrap();
    assert_eq!(m.manifest_version, "1.0");
    assert_eq!(m.bitmap_layout_version, "v1.0");
    assert_eq!(m.provenance_bitmap_version, "v1.0");
    assert_eq!(m.active_storage_mode, 8);
    assert_eq!(m.zoom_window_high, 99);
    // estate_uuid is a fresh UUID — non-empty and parseable.
    assert!(Uuid::parse_str(&m.estate_uuid).is_ok());
    assert!(m.federation_group_id.is_none());
}

#[test]
fn manifest_defaults_preserved_across_reopen() {
    // Two opens share one InMemoryStorage — requires DrawerStoreCore::open_over
    // (pub(crate)) because InMemoryDrawerStore::new always allocates a
    // fresh storage.  This is the only scenario that needs the bare core.
    let storage = Arc::new(InMemoryStorage::with_estate(Uuid::new_v4()));
    let store_a =
        DrawerStoreCore::open_over(Arc::clone(&storage) as Arc<dyn Storage>, NOW, None, false)
            .unwrap();
    let uuid_a = store_a.read_manifest().unwrap().estate_uuid;
    // Second open must see the same estate_uuid written by the first.
    let store_b =
        DrawerStoreCore::open_over(storage as Arc<dyn Storage>, NOW + 1, None, false).unwrap();
    let uuid_b = store_b.read_manifest().unwrap().estate_uuid;
    assert_eq!(uuid_a, uuid_b);
}

#[test]
fn set_meta_overwrites_and_read_manifest_picks_it_up() {
    let store = open_store();
    store
        .set_meta(ManifestKey::EstateName.as_str(), "lab")
        .unwrap();
    assert_eq!(store.read_manifest().unwrap().estate_name, "lab");
    assert_eq!(
        store
            .get_meta(ManifestKey::EstateName.as_str())
            .unwrap()
            .as_deref(),
        Some("lab")
    );
}

// -----------------------------------------------------------------
// Estate handshake: verify the FakeStore contract works against the
// concrete store
// -----------------------------------------------------------------

#[test]
fn estate_open_reads_manifest_from_concrete_store() {
    let store: Arc<dyn DrawerStore> = Arc::new(open_store());
    let owner = OwnerCredentials::new("alice");
    let estate = Estate::open(store, owner).unwrap();
    let m = estate.manifest().unwrap();
    assert_eq!(m.bitmap_layout_version, "v1.0");
}
