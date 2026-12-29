//! Keyless knowledge-graph rows are skipped by every palace import interface.

use std::sync::{Arc, Mutex};

use super::support::{keyless_palace, open_one, KEYLESS_CASES, NOW};
use genius_locus_kit::EncodeSpeed;
use vault_kit::palace_bridge::PalaceBridge;
use vault_kit::{DrawerMapping, ImportReport, MemPalaceChromaAdapter, ObsidianAdapter, VaultBridge};

#[test]
fn direct_import_refuses_keyless_kg_rows() {
    let mut failed = Vec::new();
    for case in KEYLESS_CASES {
        let result = std::panic::catch_unwind(|| {
            let root = keyless_palace(case);
            let (coord, handle) = open_one();
            let coord = Arc::new(Mutex::new(coord));
            let report = PalaceBridge::new(Arc::clone(&coord))
                .import_palace(root.path(), &handle, NOW, None, EncodeSpeed::Foreground)
                .unwrap_or_else(|e| panic!("{}: import returned {e:?}", case.name));
            assert_eq!(report, ImportReport {
                drawers_written: 1, items_skipped: case.skipped, fdc_unclassified: 2,
                ..ImportReport::default()
            }, "{}: report", case.name);
            let drawers = coord.lock().unwrap().all_drawers(&handle).unwrap();
            assert_eq!(drawers.len(), 1, "{}: drawers", case.name);
            assert_eq!(drawers[0].lineage_id, DrawerMapping::lineage_id("normal-entity"), "{}: entity lineage", case.name);
            assert_ne!(drawers[0].lineage_id, DrawerMapping::lineage_id(""), "{}: empty lineage", case.name);
            let facts = coord.lock().unwrap().recall_kg_facts(&handle).unwrap();
            assert_eq!(facts.len(), 1, "{}: KG facts", case.name);
            assert_eq!((&*facts[0].subject, &*facts[0].predicate, &*facts[0].object), ("Alpha", "knows", "Beta"), "{}: normal fact", case.name);
            if case.name == "combined" {
                let receipts = coord.lock().unwrap().diary_entries(&handle, VaultBridge::RECEIPT_AGENT_NAME, 10).unwrap();
                assert_eq!(receipts.len(), 1, "{}: receipt count", case.name);
                let receipt: serde_json::Value = serde_json::from_str(&receipts[0].entry).unwrap();
                assert_eq!(receipt["itemsSkipped"], 5, "{}: receipt", case.name);
            }
        });
        if result.is_err() { failed.push(case.name); }
    }
    assert!(failed.is_empty(), "failed cases: {failed:?}");
}

#[test]
fn mem_palace_import_refuses_keyless_kg_rows() {
    let mut failed = Vec::new();
    for case in KEYLESS_CASES {
        let result = std::panic::catch_unwind(|| {
            let root = keyless_palace(case);
            let (coord, handle) = open_one();
            let coord = Arc::new(Mutex::new(coord));
            let report = VaultBridge::new(Arc::clone(&coord), Box::new(ObsidianAdapter::new()), DrawerMapping::default())
                .import_mem_palace(root.path(), &handle, NOW, &MemPalaceChromaAdapter::new(), None, EncodeSpeed::Foreground)
                .unwrap_or_else(|e| panic!("{}: import returned {e:?}", case.name));
            assert_eq!(report, ImportReport {
                drawers_written: 2, items_skipped: case.skipped, fdc_unclassified: 2,
                ..ImportReport::default()
            }, "{}: report", case.name);
            let drawers = coord.lock().unwrap().all_drawers(&handle).unwrap();
            assert_eq!(drawers.len(), 2, "{}: drawers", case.name);
            let lineages: std::collections::HashSet<_> = drawers.iter().map(|d| d.lineage_id).collect();
            assert_eq!(lineages, [DrawerMapping::lineage_id("normal-entity"), DrawerMapping::lineage_id("normal-triple")].into_iter().collect(), "{}: normal lineages only", case.name);
            assert!(!lineages.contains(&DrawerMapping::lineage_id("")), "{}: empty lineage", case.name);
            if case.name == "combined" {
                let receipts = coord.lock().unwrap().diary_entries(&handle, VaultBridge::RECEIPT_AGENT_NAME, 10).unwrap();
                assert_eq!(receipts.len(), 1, "{}: receipt count", case.name);
                let receipt: serde_json::Value = serde_json::from_str(&receipts[0].entry).unwrap();
                assert_eq!(receipt["itemsSkipped"], 5, "{}: receipt", case.name);
            }
        });
        if result.is_err() { failed.push(case.name); }
    }
    assert!(failed.is_empty(), "failed cases: {failed:?}");
}

#[test]
fn vault_import_refuses_keyless_kg_rows() {
    let case = KEYLESS_CASES.iter().find(|c| c.name == "combined").unwrap();
    let root = keyless_palace(case);
    let (coord, handle) = open_one();
    let coord = Arc::new(Mutex::new(coord));
    let report = VaultBridge::new(Arc::clone(&coord), Box::new(MemPalaceChromaAdapter::new()), DrawerMapping::default())
        .import_vault(root.path(), &handle, NOW, None, EncodeSpeed::Foreground)
        .unwrap();
    assert_eq!(report, ImportReport { drawers_written: 2, items_skipped: 5, fdc_unclassified: 2, ..ImportReport::default() });
    let drawers = coord.lock().unwrap().all_drawers(&handle).unwrap();
    assert_eq!(drawers.len(), 2);
    let lineages: std::collections::HashSet<_> = drawers.iter().map(|d| d.lineage_id).collect();
    assert_eq!(lineages, [DrawerMapping::lineage_id("normal-entity"), DrawerMapping::lineage_id("normal-triple")].into_iter().collect());
    assert!(!lineages.contains(&DrawerMapping::lineage_id("")));
    let receipts = coord.lock().unwrap().diary_entries(&handle, VaultBridge::RECEIPT_AGENT_NAME, 10).unwrap();
    assert_eq!(receipts.len(), 1);
    let receipt: serde_json::Value = serde_json::from_str(&receipts[0].entry).unwrap();
    assert_eq!(receipt["itemsSkipped"], 5);
}
