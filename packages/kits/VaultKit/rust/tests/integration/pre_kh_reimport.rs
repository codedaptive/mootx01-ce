//! Re-imports the fixture palace into a real in-memory estate reshaped to the pre-KH shape.
//! Integration: `PalaceBridge::import_palace` reads the fixture from disk and imports it into the estate.

use std::sync::{Arc, Mutex};

use genius_locus_kit::EncodeSpeed;

use crate::palace_reimport_support::{fixture_palace_root, open_estate_with_store, reshape_to_pre_kh, NOW};
use vault_kit::palace_bridge::PalaceBridge;

#[test]
fn reimport_against_unmigrated_pre_kh_shape_files_zero_duplicates() {
    let palace_root = fixture_palace_root();
    let (coordinator, handle, store) = open_estate_with_store();
    let coordinator = Arc::new(Mutex::new(coordinator));
    PalaceBridge::new(Arc::clone(&coordinator))
        .import_palace(&palace_root, &handle, NOW, None, EncodeSpeed::Foreground)
        .unwrap();
    let (keyed, triple_ids) = reshape_to_pre_kh(&coordinator.lock().unwrap(), &handle, &store);
    assert_eq!(keyed.len(), 3);
    assert_eq!(triple_ids.len(), 2);
    let facts_before = coordinator.lock().unwrap().recall_kg_facts(&handle).unwrap();
    assert_eq!(facts_before.len(), 5);

    let second = PalaceBridge::new(Arc::clone(&coordinator))
        .import_palace(&palace_root, &handle, NOW, None, EncodeSpeed::Foreground)
        .unwrap();
    let facts_after = coordinator.lock().unwrap().recall_kg_facts(&handle).unwrap();
    assert_eq!(facts_after.len(), 5, "both unmigrated triples deduplicate");
    for fact in &facts_before {
        assert!(facts_after.iter().any(|after| after.id == fact.id));
    }
    assert_eq!(second.items_skipped, 2, "both unmigrated triples are skipped");
    let third = PalaceBridge::new(Arc::clone(&coordinator))
        .import_palace(&palace_root, &handle, NOW, None, EncodeSpeed::Foreground)
        .unwrap();
    assert_eq!(coordinator.lock().unwrap().recall_kg_facts(&handle).unwrap().len(), 5, "neither triple is refiled on a third import");
    assert_eq!(third.items_skipped, 2, "both unmigrated triples remain skipped");
}
