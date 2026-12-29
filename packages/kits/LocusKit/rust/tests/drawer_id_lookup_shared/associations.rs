// codechi:test rit
//! Association lookups across spellings.

use locus_kit::association::Association;
use locus_kit::container_fingerprint_store::RoomLevelEntry;
use locus_kit::drawer::Drawer;
use locus_kit::drawer_store::DrawerStore;
use locus_kit::error::LocusKitError;
use locus_kit::estate_types::LatticeAnchor;
use locus_kit::manifest::ManifestValues;
use persistence_kit::types::TypedValue;

use super::support::{NOW, VECTOR_LOWER, VECTOR_UPPER, SECOND_LOWER, SECOND_UPPER, each_backend, lookup, set_column, tid};

/// An active association between two drawer endpoints, filed at the epoch.
fn association(id: &str, source: &str, target: &str) -> Association {
    let mut a = Association::new(
        id.to_string(), "Wing".into(), "Room".into(), "Wing".into(), "Room".into(), "relates".into(),
        LatticeAnchor::udc("547"), "test".into(), NOW,
    );
    a.source_drawer_id = Some(source.to_string());
    a.target_drawer_id = Some(target.to_string());
    a
}

// MARK: - 8. Associations

/// `hasAssociationBetweenDrawers` finds an association whose endpoints are stored in the other
/// spelling, in either direction, and not one that is tombstoned.
#[test]
fn associations_match_other_spelling() {
    each_backend("associations_match_other_spelling", |backend| {
        let h = lookup(backend);
        let id = tid("association-edge");
        h.store.add_association(&association(&id, VECTOR_LOWER, SECOND_UPPER)).expect("add association");
        let forward = h.store.has_association_between_drawers(VECTOR_UPPER, SECOND_LOWER).unwrap_or(false);
        assert!(forward, "{backend:?}: the forward direction matches in either spelling");
        let reverse = h.store.has_association_between_drawers(SECOND_LOWER, VECTOR_UPPER).unwrap_or(false);
        assert!(reverse, "{backend:?}: the reverse direction matches in either spelling");
        set_column(&h, "associations", "id", &id, "tombstonedAt", TypedValue::Timestamp(NOW));
        let tombstoned = h.store.has_association_between_drawers(VECTOR_UPPER, SECOND_LOWER).unwrap_or(false);
        assert!(!tombstoned, "{backend:?}: a tombstoned association is not found");
    });
}

/// With no storage behind the store, the association lookup is DatabaseUnavailable, not an answer of false.
/// This exercises the Rust trait default; Swift's concrete store requires storage.
#[test]
fn association_lookup_without_storage_is_unavailable() {
    /// A store with no storage behind it: its `storage()` is the trait default, `None`.
    struct NoStorage;
    fn no_storage<T>() -> Result<T, LocusKitError> {
        Err(LocusKitError::DatabaseUnavailable("no storage".into()))
    }
    impl DrawerStore for NoStorage {
        fn read_manifest(&self) -> Result<ManifestValues, LocusKitError> {
            no_storage()
        }
        fn set_meta(&self, _key: &str, _value: &str) -> Result<(), LocusKitError> {
            no_storage()
        }
        fn all_drawers(&self) -> Result<Vec<Drawer>, LocusKitError> {
            no_storage()
        }
        fn room_level_fingerprints(&self) -> Result<Vec<RoomLevelEntry>, LocusKitError> {
            no_storage()
        }
    }
    let result = NoStorage.has_association_between_drawers(VECTOR_UPPER, SECOND_LOWER);
    assert!(matches!(result, Err(LocusKitError::DatabaseUnavailable(_))),
            "a store with no storage reports DatabaseUnavailable, not false");
}
