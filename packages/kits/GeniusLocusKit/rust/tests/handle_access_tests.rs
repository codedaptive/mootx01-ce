// codechi:test rit
use std::sync::Arc;

use genius_locus_kit::{EstateCoordinator, EstateHandle, GeniusLocusKitError};
use locus_kit::{drawer_store::DrawerStore, drawer_store_inmemory::InMemoryDrawerStore, estate_types::OwnerCredentials};

fn open(kit: &mut EstateCoordinator, owner: &str) -> EstateHandle {
    let store: Arc<dyn DrawerStore> = Arc::new(InMemoryDrawerStore::new(1_800_000_000_000, None).unwrap());
    kit.open(store, OwnerCredentials::new(owner), 0, 100).unwrap()
}

#[test]
fn writes_and_reads_are_isolated_by_handle() {
    let mut kit = EstateCoordinator::new();
    let alpha = open(&mut kit, "alpha");
    let beta = open(&mut kit, "beta");
    kit.set_meta(&alpha, "tests.handle.meta", "alpha-value").unwrap();
    assert_eq!(kit.meta(&alpha, "tests.handle.meta").unwrap().as_deref(), Some("alpha-value"));
    assert_eq!(kit.meta(&beta, "tests.handle.meta").unwrap(), None);
}

#[test]
fn stale_handle_refuses_reads_and_writes() {
    let mut kit = EstateCoordinator::new();
    let handle = open(&mut kit, "stale");
    kit.close(&handle).unwrap();
    assert!(matches!(kit.meta(&handle, "tests.handle.meta"), Err(GeniusLocusKitError::EstateNotOpen { .. })));
    assert!(matches!(kit.set_meta(&handle, "tests.handle.meta", "no"), Err(GeniusLocusKitError::EstateNotOpen { .. })));
}

#[test]
fn quiesced_handle_keeps_reads_and_refuses_writes() {
    let mut kit = EstateCoordinator::new();
    let handle = open(&mut kit, "quiesced");
    kit.set_meta(&handle, "tests.handle.meta", "before").unwrap();
    kit.quiesce(&handle).unwrap();
    assert!(matches!(kit.set_meta(&handle, "tests.handle.meta", "after"), Err(GeniusLocusKitError::EstateQuiesced { .. })));
    assert_eq!(kit.meta(&handle, "tests.handle.meta").unwrap().as_deref(), Some("before"));
}

#[test]
fn set_meta_refuses_settings() {
    let mut kit = EstateCoordinator::new();
    let handle = open(&mut kit, "settings");
    for key in ["consolidation", "feature_preference.lattice-score", "modes_config"] {
        assert!(matches!(kit.set_meta(&handle, key, "off"), Err(GeniusLocusKitError::InvalidManifest { key: ref rejected, .. }) if rejected == key), "{key}");
        assert_eq!(kit.meta(&handle, key).unwrap(), None, "{key}");
    }
    kit.set_meta(&handle, "neuronkit.dreaming.policy", "{}").unwrap();
    assert_eq!(kit.meta(&handle, "neuronkit.dreaming.policy").unwrap().as_deref(), Some("{}"));
}
