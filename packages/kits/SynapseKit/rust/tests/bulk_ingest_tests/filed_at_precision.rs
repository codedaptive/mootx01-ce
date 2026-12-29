// codechi:test zit
//! filed_at_ms round-trips millisecond precision through SQLite.

use super::*;

// ── (f) Filed-at fidelity: millisecond precision survives the round trip ─────

/// SYNAPSEKIT_SPEC B-9 (filed-at fidelity): `filed_at_ms` is passed to storage
/// unchanged as `TypedValue::Timestamp` and read back as `StoredVector.filed_at`
/// at millisecond precision. The 123 ms digits are the proof: a seconds-only
/// write or read would come back as 1_700_000_000_000.
#[test]
fn filed_at_ms_round_trips_millisecond_precision_through_sqlite() {
    let scratch = scratch_dir();
    let db = tmp_db(scratch.path());
    let side = tmp_vec(scratch.path());
    let storage = sqlite_storage(&db.to_string_lossy());
    open_schema(&storage);
    let store = VectorStore::new(storage, Some(side));

    let input = VectorPayloadInput {
        item_id: "ms-item".to_string(),
        vector_index: 0,
        payload: VectorPayload::from_engram(&engram(7)),
        model_id: "minilm".to_string(),
        model_version: "1.0.0".to_string(),
        filed_at_ms: 1_700_000_000_123,
    };
    store.add_payloads(&[input]).expect("add_payloads");

    let rows = store.vectors_for_item("ms-item").expect("vectors_for_item");
    assert_eq!(rows.len(), 1, "expected one binary row for ms-item; got {}", rows.len());
    assert_eq!(rows[0].filed_at, 1_700_000_000_123);
}
