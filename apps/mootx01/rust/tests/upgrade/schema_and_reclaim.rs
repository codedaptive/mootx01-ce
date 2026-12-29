// codechi:test rit
//! The current-schema open for ledger convergence, and the vector reclaim of the
//! retired families against live LSA rows.

#[test]
fn current_schema_upgrade_opens_declared_schema_for_ledger_convergence() {
    let src = include_str!("../../src/commands/upgrade.rs");
    let upgrade_start = src.find("fn run_schema_upgrade").expect("schema upgrade function");
    let upgrade_end = src[upgrade_start..]
        .find("const RETIRED_DENSE_FAMILY_MODEL_IDS")
        .map(|offset| upgrade_start + offset)
        .expect("schema upgrade boundary");
    let upgrade = &src[upgrade_start..upgrade_end];
    let current = upgrade
        .find("SchemaUpgradePath::Current =>")
        .expect("current schema branch");
    let current_open = upgrade[current..]
        .find("open_locus_kit_current(storage.as_ref(), false)")
        .expect("current schema branch must open declared schema");
    assert!(current_open > 0, "current schema upgrade must reach the ledger convergence seam");
}

/// The retired-model set exactly as `commands/upgrade.rs` declares it, read
/// off the source so the test drives the store with the set the command
/// ships rather than a copy that could drift.
fn shipped_retired_model_ids() -> Vec<String> {
    let src = include_str!("../../src/commands/upgrade.rs");
    let marker = "const RETIRED_DENSE_FAMILY_MODEL_IDS: [&str; ";
    let at = src.find(marker).expect("upgrade.rs declares RETIRED_DENSE_FAMILY_MODEL_IDS");
    let rest = &src[at..];
    let open = rest.find("= [").expect("array literal") + 3;
    let close = rest[open..].find(']').expect("array literal closes") + open;
    rest[open..close]
        .split(',')
        .map(|s| s.trim().trim_matches('"').to_string())
        .filter(|s| !s.is_empty())
        .collect()
}

/// `mootx01 upgrade` reclaims the vector rows of the retired audition families
/// through `VectorStore::reclaim_retired_vector_rows`. LSA is the second
/// signal of the default ensemble, so every populated estate carries live
/// `lsa-v1` float rows and the reclaim must leave them in place. A set that
/// names `lsa-v1` fails on the surviving-row assertion, not on the count.
#[test]
fn live_lsa_rows_survive_the_upgrade_reclaim_while_a_ppmi_row_goes() {
    use persistence_kit::predicate::StoragePredicate;
    use persistence_kit::types::TypedValue;
    use persistence_kit::{inmemory::InMemoryStorage, Storage};
    use std::sync::Arc;
    use synapsekit::engine::payload::VectorPayload;
    use synapsekit::VectorStore;

    let retired = shipped_retired_model_ids();
    assert!(
        retired.iter().any(|id| id == "ppmi-v1"),
        "precondition: the shipped set retires ppmi-v1; got {retired:?}"
    );
    let retired_refs: Vec<&str> = retired.iter().map(String::as_str).collect();

    const FILED_AT: i64 = 1_700_000_000;
    let storage: Arc<dyn Storage> = Arc::new(InMemoryStorage::with_estate(uuid::Uuid::new_v4()));
    storage.open(&VectorStore::schema_declaration()).expect("open vector schema");
    let store = VectorStore::new(Arc::clone(&storage), None);

    // Seed: two live LSA float rows beside one retired-family row.
    let f = |v: &[f32]| VectorPayload::from_f32(v);
    store.add_payload("drawer-a", 1, &f(&[1.0, 0.0, 0.0, 0.0]), "lsa-v1", "1.1.0", FILED_AT).unwrap();
    store.add_payload("drawer-b", 1, &f(&[0.0, 1.0, 0.0, 0.0]), "lsa-v1", "1.1.0", FILED_AT).unwrap();
    store.add_payload("drawer-a", 1, &f(&[0.0, 0.0, 1.0, 0.0]), "ppmi-v1", "1.1.0", FILED_AT).unwrap();

    let (retired_rows, _non_serving) = store
        .reclaim_retired_vector_rows(&retired_refs)
        .expect("reclaim");

    let survivors: Vec<String> = storage
        .row_store()
        .query_projected("vectors", &["model_id"], Some(&StoragePredicate::IsTrue), &[], None, None)
        .expect("query vectors")
        .iter()
        .filter_map(|row| match row.get("model_id") {
            Some(TypedValue::Text(id)) => Some(id.clone()),
            _ => None,
        })
        .collect();

    assert_eq!(retired_rows, 1, "only the ppmi-v1 row is retired");
    assert_eq!(
        survivors.iter().filter(|id| *id == "lsa-v1").count(),
        2,
        "both live lsa-v1 rows survive the reclaim; rows left: {survivors:?}"
    );
    assert!(
        !survivors.iter().any(|id| id == "ppmi-v1"),
        "the ppmi-v1 row is gone; rows left: {survivors:?}"
    );
}
