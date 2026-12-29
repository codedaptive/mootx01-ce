// codechi:test rit
//! Liveness: store listing and counts admit only Cluster A, on both stores.

use locus_kit::estate::Estate;
use persistence_kit::*;

use super::support::*;

// --- Store listing and counts ------------------------------------------------

/// Store listing and counts for one estate. The three listing reads must admit only Cluster A.
/// Undeclared raws 4 to 15 sit below the Cluster-B floor (16), so a `< 16` test
/// admits them. The ruling reads them as retired.
fn sp4_listing_mismatches(label: &str, estate: &Estate, storage: &dyn Storage) -> Vec<String> {
    let (source_id, seeded) = sp4_seed_state_facts(estate, storage, &format!("v1-{label}"));
    let all: Vec<String> = estate.all_kg_facts().expect("all_kg_facts").into_iter().map(|f| f.id).collect();
    let per_source: Vec<String> = estate
        .kg_facts_for_drawer(&source_id)
        .expect("kg_facts_for_drawer")
        .into_iter()
        .map(|f| f.id)
        .collect();
    let active = estate.count_status_kg_facts().expect("count_status_kg_facts").active;
    let mut mismatches = Vec::new();
    mismatches.extend(admitted_mismatch(&format!("{label} all_kg_facts"), &sp4_raws(&seeded, &all), &SP4_LIVING_RAWS));
    mismatches.extend(admitted_mismatch(
        &format!("{label} kg_facts_for_drawer"),
        &sp4_raws(&seeded, &per_source),
        &SP4_LIVING_RAWS,
    ));
    if active != SP4_LIVING_RAWS.len() {
        mismatches.push(format!(
            "{label} count_status_kg_facts: active {active}, ruling expects {} (raws 0-3)",
            SP4_LIVING_RAWS.len()
        ));
    }
    mismatches
}

#[test]
fn sp4_v1_listing_and_counts_admit_only_cluster_a_in_memory() {
    let (_store, estate, storage) = in_memory_estate("sp4-v1-memory");
    let mismatches = sp4_listing_mismatches("in-memory", &estate, storage.as_ref());
    assert!(mismatches.is_empty(), "{}", mismatches.join("\n"));
}

#[test]
fn sp4_v1_listing_and_counts_admit_only_cluster_a_sqlite() {
    let f = fixture();
    let mismatches = sp4_listing_mismatches("sqlite", &f.estate, f.storage.as_ref());
    assert!(mismatches.is_empty(), "{}", mismatches.join("\n"));
}
