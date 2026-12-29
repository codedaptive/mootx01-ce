// codechi:test rit
//! Liveness: fact-vector debt and retired-fact vector holders, on both stores.

use locus_kit::drawer_store::DrawerStore;
use locus_kit::estate::Estate;
use locus_kit::kg_fact::KGFact;
use persistence_kit::*;

use super::support::*;

// --- Fact-vector debt and retired-fact holders -------------------------------

/// The complement of Cluster A over every raw a 6-bit field holds: the raws the
/// ruling reads as retired.
fn sp4_retired_raws() -> Vec<i64> {
    RAW_RANGE.filter(|raw| !SP4_LIVING_RAWS.contains(raw)).collect()
}

/// Fact-vector debt. A fact is owed vectors when bit 14 is clear and its
/// state is living. Undeclared raws 4 and 15 are retired, so they must not be owed.
fn sp4_vector_debt_mismatches(label: &str, store: &dyn DrawerStore, estate: &Estate, storage: &dyn Storage) -> Vec<String> {
    let (_source, seeded) = sp4_seed_state_facts(estate, storage, &format!("v5b-debt-{label}"));
    let owed: Vec<String> = store
        .fact_vector_debt_batch(1000, None)
        .expect("fact_vector_debt_batch")
        .into_iter()
        .map(|f| f.id)
        .collect();
    let mut mismatches = Vec::new();
    mismatches.extend(admitted_mismatch(
        &format!("{label} fact_vector_debt_batch"),
        &sp4_raws(&seeded, &owed),
        &SP4_LIVING_RAWS,
    ));
    let count = store.count_fact_vector_debt().expect("count_fact_vector_debt");
    if count != SP4_LIVING_RAWS.len() {
        mismatches.push(format!(
            "{label} count_fact_vector_debt: {count}, ruling expects {} (raws 0-3)",
            SP4_LIVING_RAWS.len()
        ));
    }
    mismatches
}

/// Retired-fact holders. A retired fact that still holds vectors (bit 14
/// set) must be listed for reclaim. Every state raw outside Cluster A is retired by
/// the ruling, so the holder set is the whole complement of Cluster A.
fn sp4_vector_holder_mismatches(label: &str, store: &dyn DrawerStore, estate: &Estate, storage: &dyn Storage) -> Vec<String> {
    let (_source, seeded) = sp4_seed_state_facts(estate, storage, &format!("v5b-holder-{label}"));
    for id in seeded.keys() {
        write_bitmap(storage, "kg_facts", id, "operationalBitmap", KGFact::FACT_VECTORS_INDEXED_FLAG);
    }
    let holders: Vec<String> = store
        .retired_fact_vector_holders(1000, None)
        .expect("retired_fact_vector_holders");
    let mut mismatches = Vec::new();
    mismatches.extend(admitted_mismatch(
        &format!("{label} retired_fact_vector_holders"),
        &sp4_raws(&seeded, &holders),
        &sp4_retired_raws(),
    ));
    let count = store.count_retired_fact_vector_holders().expect("count_retired_fact_vector_holders");
    if count != sp4_retired_raws().len() {
        mismatches.push(format!(
            "{label} count_retired_fact_vector_holders: {count}, ruling expects {} (every raw outside 0-3)",
            sp4_retired_raws().len()
        ));
    }
    mismatches
}

#[test]
fn sp4_v5b_fact_vector_debt_admits_only_cluster_a_in_memory() {
    let (store, estate, storage) = in_memory_estate("sp4-v5b-debt-memory");
    let mismatches = sp4_vector_debt_mismatches("in-memory", &*store, &estate, storage.as_ref());
    assert!(mismatches.is_empty(), "{}", mismatches.join("\n"));
}

#[test]
fn sp4_v5b_fact_vector_debt_admits_only_cluster_a_sqlite() {
    let f = fixture();
    let mismatches = sp4_vector_debt_mismatches("sqlite", &*f.store, &f.estate, f.storage.as_ref());
    assert!(mismatches.is_empty(), "{}", mismatches.join("\n"));
}

#[test]
fn sp4_v5b_retired_holders_cover_every_non_cluster_a_raw_in_memory() {
    let (store, estate, storage) = in_memory_estate("sp4-v5b-holder-memory");
    let mismatches = sp4_vector_holder_mismatches("in-memory", &*store, &estate, storage.as_ref());
    assert!(mismatches.is_empty(), "{}", mismatches.join("\n"));
}

#[test]
fn sp4_v5b_retired_holders_cover_every_non_cluster_a_raw_sqlite() {
    let f = fixture();
    let mismatches = sp4_vector_holder_mismatches("sqlite", &*f.store, &f.estate, f.storage.as_ref());
    assert!(mismatches.is_empty(), "{}", mismatches.join("\n"));
}
