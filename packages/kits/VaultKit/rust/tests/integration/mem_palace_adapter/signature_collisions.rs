//! Import collisions through the real palace and vault bridges.
use std::sync::{Arc, Mutex};

use super::support::{open_one, replace_triples, replace_with_colliding_tunnels, temporary_palace_copy, NOW};
use genius_locus_kit::EncodeSpeed;
use vault_kit::palace_bridge::PalaceBridge;
use vault_kit::{DrawerMapping, MemPalaceChromaAdapter, ObsidianAdapter, VaultBridge};

#[test]
fn colliding_kg_triples_are_both_imported() {
    let root = temporary_palace_copy();
    replace_triples(root.path(), &[
        ("a", "a\u{1F}b", "c", "d", "drawer_alpha_0001"),
        ("b", "a", "b\u{1F}c", "d", "drawer_alpha_0001"),
    ]);
    let (coord, handle) = open_one();
    let coord = Arc::new(Mutex::new(coord));
    let first = PalaceBridge::new(Arc::clone(&coord)).import_palace(root.path(), &handle, NOW, None, EncodeSpeed::Foreground).unwrap();
    assert_eq!(coord.lock().unwrap().recall_kg_facts(&handle).unwrap().len(), 2);
    assert_eq!(first.items_skipped, 0);
    let second = PalaceBridge::new(Arc::clone(&coord)).import_palace(root.path(), &handle, NOW, None, EncodeSpeed::Foreground).unwrap();
    assert_eq!(coord.lock().unwrap().recall_kg_facts(&handle).unwrap().len(), 2);
    assert_eq!(second.items_skipped, 2);
}

#[test]
fn canonically_equivalent_triples_are_both_imported() {
    let root = temporary_palace_copy();
    replace_triples(root.path(), &[
        ("a", "\u{212B}", "predicate", "object", "drawer_alpha_0001"),
        ("b", "A\u{30A}", "predicate", "object", "drawer_alpha_0001"),
    ]);
    let (coord, handle) = open_one();
    let coord = Arc::new(Mutex::new(coord));
    let first = PalaceBridge::new(Arc::clone(&coord)).import_palace(root.path(), &handle, NOW, None, EncodeSpeed::Foreground).unwrap();
    assert_eq!(coord.lock().unwrap().recall_kg_facts(&handle).unwrap().len(), 2);
    assert_eq!(first.items_skipped, 0);
    let second = PalaceBridge::new(Arc::clone(&coord)).import_palace(root.path(), &handle, NOW, None, EncodeSpeed::Foreground).unwrap();
    assert_eq!(coord.lock().unwrap().recall_kg_facts(&handle).unwrap().len(), 2);
    assert_eq!(second.items_skipped, 2);
}

#[test]
fn anchorless_triples_with_equal_parts_are_one_claim() {
    for (second_object, expected) in [("object", 1), ("other", 2)] {
        let root = temporary_palace_copy();
        replace_triples(root.path(), &[
            ("a", "subject", "predicate", "object", ""),
            ("b", "subject", "predicate", second_object, ""),
        ]);
        let (coord, handle) = open_one();
        let coord = Arc::new(Mutex::new(coord));
        PalaceBridge::new(Arc::clone(&coord)).import_palace(root.path(), &handle, NOW, None, EncodeSpeed::Foreground).unwrap();
        assert_eq!(coord.lock().unwrap().recall_kg_facts(&handle).unwrap().len(), expected, "second object {second_object}");
    }
}

#[test]
fn colliding_tunnels_are_both_created_on_palace_import() {
    let root = temporary_palace_copy();
    replace_with_colliding_tunnels(root.path());
    let (coord, handle) = open_one();
    let coord = Arc::new(Mutex::new(coord));
    let first = PalaceBridge::new(Arc::clone(&coord)).import_palace(root.path(), &handle, NOW, None, EncodeSpeed::Foreground).unwrap();
    assert_eq!(first.tunnels_created, 2);
    let second = PalaceBridge::new(Arc::clone(&coord)).import_palace(root.path(), &handle, NOW, None, EncodeSpeed::Foreground).unwrap();
    assert_eq!(second.tunnels_created, 0);
}

#[test]
fn colliding_tunnels_are_both_created_on_vault_import() {
    let root = temporary_palace_copy();
    replace_with_colliding_tunnels(root.path());
    let (coord, handle) = open_one();
    let coord = Arc::new(Mutex::new(coord));
    let mut bridge = VaultBridge::new(Arc::clone(&coord), Box::new(ObsidianAdapter::new()), DrawerMapping::default());
    let adapter = MemPalaceChromaAdapter::new();
    let first = bridge.import_mem_palace(root.path(), &handle, NOW, &adapter, None, EncodeSpeed::Foreground).unwrap();
    assert_eq!(first.tunnels_created, 2);
    let second = bridge.import_mem_palace(root.path(), &handle, NOW, &adapter, None, EncodeSpeed::Foreground).unwrap();
    assert_eq!(second.tunnels_created, 0);
}
