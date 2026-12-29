// codechi:test rit
use std::sync::{Arc, Mutex};

use locus_kit::container_fingerprint_store::RoomLevelEntry;
use locus_kit::drawer::Drawer;
use locus_kit::drawer_store::DrawerStore;
use locus_kit::error::LocusKitError;
use locus_kit::manifest::ManifestValues;
use substrate_types::hlc::{HLCGenerator, HLC};

const NOW: i64 = 4_000_000_000_000;
const NODE: i32 = 73;

#[test]
fn arc_trait_object_forwards_to_store_generator() {
    struct FakeStore(Mutex<HLCGenerator>);
    impl DrawerStore for FakeStore {
        fn read_manifest(&self) -> Result<ManifestValues, LocusKitError> {
            Err(LocusKitError::DatabaseUnavailable("no storage".into()))
        }
        fn set_meta(&self, _key: &str, _value: &str) -> Result<(), LocusKitError> {
            Err(LocusKitError::DatabaseUnavailable("no storage".into()))
        }
        fn all_drawers(&self) -> Result<Vec<Drawer>, LocusKitError> {
            Err(LocusKitError::DatabaseUnavailable("no storage".into()))
        }
        fn room_level_fingerprints(&self) -> Result<Vec<RoomLevelEntry>, LocusKitError> {
            Err(LocusKitError::DatabaseUnavailable("no storage".into()))
        }
        fn draw_audit_stamp(&self, now_millis: i64) -> Result<HLC, LocusKitError> {
            Ok(self.0.lock().unwrap().send(now_millis).unwrap())
        }
    }
    let store: Arc<dyn DrawerStore> = Arc::new(FakeStore(Mutex::new(HLCGenerator::new(NODE))));
    let first = <Arc<dyn DrawerStore> as DrawerStore>::draw_audit_stamp(&store, NOW);
    assert!(matches!(first, Ok(stamp) if stamp == HLC::new(NOW, 0, NODE)));
    let second = <Arc<dyn DrawerStore> as DrawerStore>::draw_audit_stamp(&store, NOW);
    assert!(matches!(second, Ok(stamp) if stamp == HLC::new(NOW, 1, NODE)));
}

#[test]
fn minimal_store_default_refuses_draw() {
    struct NoStorage;
    fn unavailable<T>() -> Result<T, LocusKitError> {
        Err(LocusKitError::DatabaseUnavailable("no storage".into()))
    }
    impl DrawerStore for NoStorage {
        fn read_manifest(&self) -> Result<ManifestValues, LocusKitError> {
            unavailable()
        }
        fn set_meta(&self, _key: &str, _value: &str) -> Result<(), LocusKitError> {
            unavailable()
        }
        fn all_drawers(&self) -> Result<Vec<Drawer>, LocusKitError> {
            unavailable()
        }
        fn room_level_fingerprints(&self) -> Result<Vec<RoomLevelEntry>, LocusKitError> {
            unavailable()
        }
    }
    assert!(matches!(NoStorage.draw_audit_stamp(NOW), Err(LocusKitError::DatabaseUnavailable(_))));
}
