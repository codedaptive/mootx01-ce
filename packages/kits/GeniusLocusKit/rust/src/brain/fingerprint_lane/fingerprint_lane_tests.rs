// codechi:test rit
// brain/fingerprint_lane/fingerprint_lane_tests.rs — unit tests of the
// structural fingerprint lane's path choice and writes.

use std::sync::Arc;

use synapsekit::VectorStore;

use super::*;

#[test]
fn matrix_path_starts_at_three_units() {
    assert!(!takes_matrix_path(0));
    assert!(!takes_matrix_path(1));
    assert!(!takes_matrix_path(2));
    assert!(takes_matrix_path(3));
    assert!(takes_matrix_path(10));
    assert_eq!(MIN_INTRA_ITEM_UNITS, 3);
}

#[test]
fn write_without_vector_store_is_a_dark_lane() {
    assert!(!write_structural_fingerprint(
        None,
        "d1",
        "Batch S4 used Rhenium wire. Tests on Rhenium passed. Labs shipped Rhenium early.",
        0
    ));
}

fn lane_store() -> Arc<VectorStore> {
    let storage: Arc<dyn persistence_kit::Storage> =
        Arc::new(persistence_kit::inmemory::InMemoryStorage::with_estate(uuid::Uuid::new_v4()));
    storage.open(&VectorStore::schema_declaration()).expect("open vector schema");
    Arc::new(VectorStore::new(storage, None))
}

const LANE_TEXTS: [(&str, &str); 4] = [
    ("d1", "Batch S4 used Rhenium wire. Tests on Rhenium passed. Labs shipped Rhenium early."),
    ("d2", "Marta Kowalski moved the Gdansk warehouse to Rotterdam in March 2024. The Rotterdam lease costs 48000 euros. Kowalski signed the lease on 3 March."),
    ("d3", "Calibration of the Rhenium furnace failed twice on Tuesday."),
    ("d4", ""),
];

/// One batched lane write leaves the same entries as one single-drawer
/// write per drawer, skips empty content, and counts what it wrote.
#[test]
fn batched_lane_write_matches_single_drawer_writes() {
    let single = lane_store();
    let batched = lane_store();
    let mut singles = 0;
    for (id, content) in LANE_TEXTS {
        if write_structural_fingerprint(Some(&single), id, content, 1_000) {
            singles += 1;
        }
    }
    let written = write_structural_fingerprints(Some(&batched), &LANE_TEXTS, 1_000).unwrap();
    assert_eq!(written, singles);
    assert!(written >= 2, "fixture must produce fingerprints, got {written}");
    for (id, content) in LANE_TEXTS.iter().filter(|(_, c)| !c.is_empty()) {
        let probe = structural_fingerprint(id, content);
        let x = single.find_nearest(&probe, DISTILLATION_LANE_MODEL_ID, 4).unwrap();
        let y = batched.find_nearest(&probe, DISTILLATION_LANE_MODEL_ID, 4).unwrap();
        let fx: Vec<_> = x.iter().map(|h| (h.item_id.clone(), h.distance)).collect();
        let fy: Vec<_> = y.iter().map(|h| (h.item_id.clone(), h.distance)).collect();
        assert_eq!(fx, fy, "probe for {id}");
    }
}

#[test]
fn batched_lane_write_without_vector_store_writes_nothing() {
    assert_eq!(write_structural_fingerprints(None, &LANE_TEXTS, 0), Ok(0));
}
