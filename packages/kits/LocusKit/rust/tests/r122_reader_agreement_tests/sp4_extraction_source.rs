// codechi:test rit
//! Liveness: the fact-extraction source predicate and the extraction-debt read, on both stores.

use std::collections::BTreeMap;
use locus_kit::adjectives::State;
use locus_kit::drawer::Drawer;
use locus_kit::drawer_store::DrawerStore;
use locus_kit::estate::Estate;
use persistence_kit::*;

use super::support::*;

// --- Extraction source predicate and extraction debt -------------------------

/// The extraction source, the row form. `is_fact_extraction_source` must be true exactly for
/// Cluster A and raw 16, and false for a tombstoned drawer whatever its state.
#[test]
fn sp4_v3_is_fact_extraction_source_admits_cluster_a_and_superseded_only() {
    let source_raws = sp4_source_raws();
    let mut mismatches = Vec::new();
    for raw in RAW_RANGE {
        let mut drawer = Drawer::new(
            format!("sp4-v3-{raw}"),
            "sp4 v3 content",
            SP4_PARENT,
            "sp4-fixture",
            NOW,
            "sp4-test",
        );
        drawer.adjective_bitmap = raw;
        let expected = source_raws.contains(&raw);
        let actual = drawer.is_fact_extraction_source();
        if actual != expected {
            mismatches.push(format!("is_fact_extraction_source: raw {raw} reads {actual}, ruling expects {expected}"));
        }
    }
    for raw in [0, State::Superseded.raw_value()] {
        let mut drawer = Drawer::new(
            format!("sp4-v3-tombstone-{raw}"),
            "sp4 v3 content",
            SP4_PARENT,
            "sp4-fixture",
            NOW,
            "sp4-test",
        );
        drawer.adjective_bitmap = raw;
        drawer.tombstoned_at = Some(NOW);
        if drawer.is_fact_extraction_source() {
            mismatches.push(format!("is_fact_extraction_source: tombstoned raw {raw} reads true, ruling expects false"));
        }
    }
    assert!(mismatches.is_empty(), "{}", mismatches.join("\n"));
}

/// The extraction source, the extraction-debt read. A drawer is owed fact extraction when it is a
/// fact-extraction source with no extracted-facts bit. With one drawer per state
/// raw, the owed set must be Cluster A plus raw 16.
fn sp4_extraction_debt_mismatches(
    label: &str,
    store: &dyn DrawerStore,
    estate: &Estate,
    storage: &dyn Storage,
) -> Vec<String> {
    let mut seeded = BTreeMap::new();
    for raw in RAW_RANGE {
        let content = format!("sp4 v3 debt {label} raw {raw}");
        let drawer = sp4_capture(estate, &content, NOW + raw);
        write_bitmap(storage, "drawers", &drawer.id, "adjectiveBitmap", raw);
        let stored = stored_bitmap(storage, "drawers", &drawer.id, "adjectiveBitmap") & 63;
        assert_eq!(stored, raw, "fixture stores state raw {raw} on drawer {}", drawer.id);
        seeded.insert(drawer.id, raw);
    }
    let owed: Vec<String> = store
        .fact_extraction_debt_batch(1000, None)
        .expect("fact_extraction_debt_batch")
        .into_iter()
        .map(|d| d.id)
        .collect();
    let mut mismatches = Vec::new();
    mismatches.extend(admitted_mismatch(
        &format!("{label} fact_extraction_debt_batch"),
        &sp4_raws(&seeded, &owed),
        &sp4_source_raws(),
    ));
    let count = store.count_fact_extraction_debt().expect("count_fact_extraction_debt");
    if count != sp4_source_raws().len() {
        mismatches.push(format!(
            "{label} count_fact_extraction_debt: {count}, ruling expects {} (raws 0-3 and 16)",
            sp4_source_raws().len()
        ));
    }
    mismatches
}

#[test]
fn sp4_v3_extraction_debt_admits_cluster_a_and_superseded_in_memory() {
    let (store, estate, storage) = in_memory_estate("sp4-v3-memory");
    let mismatches = sp4_extraction_debt_mismatches("in-memory", &*store, &estate, storage.as_ref());
    assert!(mismatches.is_empty(), "{}", mismatches.join("\n"));
}

#[test]
fn sp4_v3_extraction_debt_admits_cluster_a_and_superseded_sqlite() {
    let f = fixture();
    let mismatches = sp4_extraction_debt_mismatches("sqlite", &*f.store, &f.estate, f.storage.as_ref());
    assert!(mismatches.is_empty(), "{}", mismatches.join("\n"));
}
