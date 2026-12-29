// codechi:test zit
//! add, get, delete and upsert round trips of the store.

use super::*;

#[test]
fn add_get_round_trip_preserves_engram_bytes() {
    let store = fresh_store();
    let engram = Engram::new(0xDEAD_BEEF_CAFE_BABE,
                             0x0123_4567_89AB_CDEF,
                             0xFFFF_0000_FFFF_0000,
                             0x0000_FFFF_0000_FFFF);
    store
        .add_vector("item-A", &engram, "minilm", "1.0.0", FILED_AT_1)
        .expect("add");

    let fetched = store
        .get_vector("item-A", "minilm")
        .expect("get");
    assert_eq!(fetched, Some(engram));
}

#[test]
fn get_vector_returns_none_for_unknown_item() {
    let store = fresh_store();
    let result = store.get_vector("never-existed", "minilm").expect("get");
    assert_eq!(result, None);
}

#[test]
fn multiple_models_stored_for_same_item() {
    let store = fresh_store();
    let minilm = Engram::new(0x1111, 0x2222, 0x3333, 0x4444);
    let gemma  = Engram::new(0xAAAA, 0xBBBB, 0xCCCC, 0xDDDD);
    store.add_vector("item-X", &minilm, "minilm", "1.0.0", FILED_AT_1)
         .expect("add minilm");
    store.add_vector("item-X", &gemma, "gemma", "300m", FILED_AT_1)
         .expect("add gemma");

    assert_eq!(store.get_vector("item-X", "minilm").unwrap(), Some(minilm));
    assert_eq!(store.get_vector("item-X", "gemma").unwrap(), Some(gemma));
}

#[test]
fn vectors_for_item_returns_all_ordered_by_filed_at_ascending() {
    let store = fresh_store();
    let e1 = Engram::new(1, 0, 0, 0);
    let e2 = Engram::new(2, 0, 0, 0);
    let e3 = Engram::new(3, 0, 0, 0);

    // Insert out of chronological order to exercise the ORDER BY.
    store.add_vector("item-Y", &e2, "mB", "1", FILED_AT_2).expect("add e2");
    store.add_vector("item-Y", &e3, "mC", "1", FILED_AT_3).expect("add e3");
    store.add_vector("item-Y", &e1, "mA", "1", FILED_AT_1).expect("add e1");

    let all = store.vectors_for_item("item-Y").expect("list");
    assert_eq!(all.len(), 3);
    let engrams: Vec<Engram> = all.iter().map(|r| r.engram).collect();
    assert_eq!(engrams, vec![e1, e2, e3]);
    let models: Vec<&str> = all.iter().map(|r| r.model_id.as_str()).collect();
    assert_eq!(models, vec!["mA", "mB", "mC"]);
    let filed: Vec<i64> = all.iter().map(|r| r.filed_at).collect();
    assert_eq!(filed, vec![FILED_AT_1, FILED_AT_2, FILED_AT_3]);
}

#[test]
fn delete_vector_removes_row() {
    let store = fresh_store();
    let engram = Engram::new(0x42, 0, 0, 0);
    store.add_vector("item-Z", &engram, "minilm", "1.0.0", FILED_AT_1)
         .expect("add");
    store.delete_vector("item-Z", "minilm").expect("delete");

    let fetched = store.get_vector("item-Z", "minilm").expect("get");
    assert_eq!(fetched, None);
}

#[test]
fn model_and_version_round_trip() {
    let store = fresh_store();
    let engram = Engram::new(0xAA, 0xBB, 0xCC, 0xDD);
    store
        .add_vector("item-V", &engram, "minilm-v6", "1.0.0-alpha.3", FILED_AT_1)
        .expect("add");

    let rows = store.vectors_for_item("item-V").expect("list");
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].item_id, "item-V");
    assert_eq!(rows[0].vector_index, 0);
    assert_eq!(rows[0].model_id, "minilm-v6");
    assert_eq!(rows[0].model_version, "1.0.0-alpha.3");
    assert_eq!(rows[0].engram, engram);
    assert_eq!(rows[0].filed_at, FILED_AT_1);
}

#[test]
fn add_vector_upserts_on_same_item_and_model() {
    let store = fresh_store();
    let first  = Engram::new(1, 2, 3, 4);
    let second = Engram::new(5, 6, 7, 8);

    store.add_vector("item-UP", &first, "minilm", "1.0.0", FILED_AT_1)
         .expect("add first");
    store.add_vector("item-UP", &second, "minilm", "1.0.1", FILED_AT_2)
         .expect("add second");

    // The conflict path UPDATEs in place; the stored engram is the
    // most recent one and only one row exists for this item.
    assert_eq!(store.get_vector("item-UP", "minilm").unwrap(), Some(second));
    let rows = store.vectors_for_item("item-UP").expect("list");
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].engram, second);
    assert_eq!(rows[0].model_version, "1.0.1");
}

#[test]
fn fresh_store_returns_empty_for_unknown_item() {
    let store = fresh_store();
    let rows = store.vectors_for_item("no-such-item").expect("list");
    assert!(rows.is_empty());
}
