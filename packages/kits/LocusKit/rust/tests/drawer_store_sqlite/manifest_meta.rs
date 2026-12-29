// codechi:test zit
//! Manifest defaults and estate meta on `SqliteDrawerStore`.

use locus_kit::drawer_store::DrawerStore;
use locus_kit::manifest::ManifestKey;
use uuid::Uuid;

use super::support::{TempDb, open_sqlite};

// ---------------------------------------------------------------------------
// § 1 — Manifest defaults (parity with InMemoryDrawerStore)
// ---------------------------------------------------------------------------

#[test]
fn manifest_defaults_populated_on_first_open() {
    let db = TempDb::new();
    let store = open_sqlite(db.path());
    let m = store.read_manifest().unwrap();
    assert_eq!(m.manifest_version, "1.0");
    assert_eq!(m.bitmap_layout_version, "v1.0");
    assert_eq!(m.provenance_bitmap_version, "v1.0");
    assert_eq!(m.active_storage_mode, 8);
    assert_eq!(m.zoom_window_high, 99);
    assert!(Uuid::parse_str(&m.estate_uuid).is_ok());
    assert!(m.federation_group_id.is_none());
}

#[test]
fn set_meta_and_get_meta_round_trip() {
    let db = TempDb::new();
    let store = open_sqlite(db.path());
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

/// The public `Estate` consumer key-value surface (`set_meta`/`meta`) round-trips
/// a namespaced value and survives reopen. This is the substrate-owned persistence
/// primitive upper layers (e.g. NeuronKit's daemons) use instead of a host-owned
/// store.
#[test]
fn estate_meta_round_trips_across_reopen() {
    use locus_kit::estate::Estate;
    use locus_kit::estate_types::OwnerCredentials;
    use std::sync::Arc;

    let db = TempDb::new();
    let key = "neuronkit.dreaming.policy";
    let value = r#"{"minConfidence":0.7}"#;

    {
        let store = Arc::new(open_sqlite(db.path()));
        let estate = Estate::open(store, OwnerCredentials::new("owner")).unwrap();
        assert_eq!(estate.meta(key).unwrap(), None, "absent before first write");
        estate.set_meta(key, value).unwrap();
        assert_eq!(estate.meta(key).unwrap().as_deref(), Some(value));
    }
    // Reopen the same database — the value persisted.
    let store = Arc::new(open_sqlite(db.path()));
    let estate = Estate::open(store, OwnerCredentials::new("owner")).unwrap();
    assert_eq!(
        estate.meta(key).unwrap().as_deref(),
        Some(value),
        "consumer manifest value must survive a restart"
    );
}
