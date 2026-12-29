// codechi:test rit
// The source's token: a store that exposes no storage, and a token minted for
// another database, are refused before any write.

use std::sync::Arc;

use genius_locus_kit::coordinator::{EstateKind, GeniusLocusKitError};
use genius_locus_kit::EstateCoordinator;
use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
use persistence_kit::inmemory::InMemoryStorage;
use persistence_kit::Storage;
use uuid::Uuid;

use super::support::{
    assert_refused, glk_layout_registered, manifest_rows, models, new_source, owner, params, stamp_of, token, NOW,
};

struct StorageLessDrawerStore(InMemoryDrawerStore);

impl DrawerStore for StorageLessDrawerStore {
    fn read_manifest(&self) -> Result<locus_kit::manifest::ManifestValues, locus_kit::error::LocusKitError> {
        self.0.read_manifest()
    }

    fn set_meta(&self, key: &str, value: &str) -> Result<(), locus_kit::error::LocusKitError> {
        self.0.set_meta(key, value)
    }

    fn all_drawers(&self) -> Result<Vec<locus_kit::drawer::Drawer>, locus_kit::error::LocusKitError> {
        self.0.all_drawers()
    }

    fn room_level_fingerprints(&self) -> Result<Vec<locus_kit::container_fingerprint_store::RoomLevelEntry>, locus_kit::error::LocusKitError> {
        self.0.room_level_fingerprints()
    }
}

#[test]
fn a_store_that_exposes_no_storage_is_refused_by_provision() {
    let storage = Arc::new(InMemoryStorage::with_estate(Uuid::new_v4()));
    let new_database = token(storage.as_ref());
    let inner = InMemoryDrawerStore::with_storage(Arc::clone(&storage), NOW, None).expect("drawer store");
    let store: Arc<dyn DrawerStore> = Arc::new(StorageLessDrawerStore(inner));
    assert!(store.storage().is_none(), "the store exposes no storage");
    let storage: Arc<dyn Storage> = storage;
    let manifest = manifest_rows(&storage);
    let mut coord = EstateCoordinator::new();

    let outcome = coord.provision(new_database, store, Arc::clone(&storage), None, owner(),
        params(EstateKind::Glk), models());

    match outcome {
        Err(GeniusLocusKitError::UnderlyingEstateFailure { reason }) => assert_eq!(
            reason,
            "source database cannot be matched to the new-database token: the store exposes no storage"
        ),
        other => panic!("expected missing-storage refusal, got {other:?}"),
    }
    assert_eq!(stamp_of(&storage), None, "no stamp was written");
    assert_eq!(manifest_rows(&storage), manifest, "the manifest is unchanged");
    assert!(glk_layout_registered(&storage).is_empty(), "no GLK schema was opened");
    assert!(coord.handles().is_empty(), "no estate was admitted");
}

#[test]
fn a_token_minted_for_another_database_is_refused_by_provision() {
    let elsewhere = token(&InMemoryStorage::with_estate(Uuid::new_v4()));
    let (_, store, storage) = new_source();
    let manifest = manifest_rows(&storage);
    let mut coord = EstateCoordinator::new();

    let outcome = coord.provision(elsewhere, store, Arc::clone(&storage), None, owner(),
        params(EstateKind::Glk), models());

    assert_refused(outcome, "minted for another database");
    assert_eq!(stamp_of(&storage), None, "no stamp was written");
    assert_eq!(manifest_rows(&storage), manifest, "the manifest is unchanged");
    assert!(glk_layout_registered(&storage).is_empty(), "no GLK schema was opened");
    assert!(coord.handles().is_empty(), "no estate was admitted");
}
