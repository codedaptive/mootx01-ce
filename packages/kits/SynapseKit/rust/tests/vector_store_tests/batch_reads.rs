// codechi:test rit
//! vectors_for_item_ids: every present id across the statement bound, index and
//! model select the rows, order-free, empty input.

use super::*;

// ── vectors_for_item_ids: the batched payload read (SYNAPSEKIT_INTERFACE 2.12.0) ──

const BATCH_MODEL: &str = "batched-read-model";

/// A distinct engram per index, so a row read back under the wrong id cannot
/// compare equal.
fn batch_engram(i: u64) -> Engram {
    Engram::new(i.wrapping_mul(0x9E37_79B9_7F4A_7C15), i, !i, i << 7)
}

/// Write `count` engrams (vector index 0) and, for every even index, a float
/// payload (vector index 1). Ids are `item-<i>`.
fn populate_batch(store: &VectorStore, count: u64) -> Vec<String> {
    use synapsekit::{VectorPayload, VectorPayloadInput};
    let mut inputs = Vec::new();
    let mut ids = Vec::new();
    for i in 0..count {
        let id = format!("item-{i}");
        ids.push(id.clone());
        inputs.push(VectorPayloadInput {
            item_id: id.clone(), vector_index: 0, payload: VectorPayload::from_engram(&batch_engram(i)),
            model_id: BATCH_MODEL.into(), model_version: "1".into(), filed_at_ms: FILED_AT_1,
        });
        if i % 2 == 0 {
            inputs.push(VectorPayloadInput {
                item_id: id, vector_index: 1, payload: VectorPayload::from_f32(&[i as f32, 1.0, -1.0]),
                model_id: BATCH_MODEL.into(), model_version: "1".into(), filed_at_ms: FILED_AT_1,
            });
        }
    }
    store.add_payloads(&inputs).expect("add_payloads");
    ids
}

/// 1,000 ids cross the 900-id statement bound, one id has no row: every
/// present id round-trips to the payload `get_payload` returns, the missing
/// id is absent, and nothing else is in the map.
#[test]
fn vectors_for_item_ids_reads_every_present_id_across_the_statement_bound() {
    let store = fresh_store();
    let mut ids = populate_batch(&store, 1_000);
    ids.push("never-written".into());
    let read = store.vectors_for_item_ids(&ids, BATCH_MODEL, 0).expect("batched read");
    assert_eq!(read.len(), 1_000, "every written id, and only those, is in the map");
    assert!(!read.contains_key("never-written"), "an id with no row is absent");
    for i in (0..1_000u64).step_by(97) {
        let id = format!("item-{i}");
        let single = store.get_payload(&id, 0, BATCH_MODEL).expect("get_payload");
        assert_eq!(read.get(&id).cloned(), single, "{id}: the batch equals the per-id read");
        assert_eq!(read[&id].as_engram().expect("engram"), batch_engram(i), "{id}: the engram round-trips");
    }
}

/// The vector index and the model id select the rows: index 1 reads the float
/// rows only (written for even ids), another model reads nothing.
#[test]
fn vectors_for_item_ids_vector_index_and_model_select_the_rows() {
    let store = fresh_store();
    let ids = populate_batch(&store, 10);
    let floats = store.vectors_for_item_ids(&ids, BATCH_MODEL, 1).expect("batched read");
    let mut keys: Vec<String> = floats.keys().cloned().collect();
    keys.sort();
    let mut want: Vec<String> = (0..10).step_by(2).map(|i| format!("item-{i}")).collect();
    want.sort();
    assert_eq!(keys, want);
    assert_eq!(floats["item-4"].as_f32_vec().expect("floats"), vec![4.0, 1.0, -1.0]);
    let other = store.vectors_for_item_ids(&ids, "another-model", 0).expect("batched read");
    assert!(other.is_empty(), "rows under another model are never read");
}

/// The map is independent of the order and multiplicity of the ids, and an
/// empty id list reads nothing.
#[test]
fn vectors_for_item_ids_result_is_order_free_and_empty_input_reads_nothing() {
    let store = fresh_store();
    let ids = populate_batch(&store, 20);
    let forward = store.vectors_for_item_ids(&ids, BATCH_MODEL, 0).expect("batched read");
    let mut doubled: Vec<String> = ids.iter().rev().cloned().collect();
    doubled.extend(ids.iter().cloned());
    let shuffled = store.vectors_for_item_ids(&doubled, BATCH_MODEL, 0).expect("batched read");
    assert_eq!(forward, shuffled);
    assert!(store.vectors_for_item_ids(&[], BATCH_MODEL, 0).expect("empty").is_empty());
}
