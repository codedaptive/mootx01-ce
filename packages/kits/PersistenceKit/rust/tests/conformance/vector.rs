//! Vector-storage accommodation fixtures (`vector_fixtures`).

use persistence_kit::{Column, StoragePredicate, TypedValue};
use std::collections::BTreeMap;
use uuid::Uuid;

use super::support::{Factory, vector_accommodation_schema};

/// Vector-storage accommodation guarantee. PersistenceKit owns no
/// k-NN engine; dense-embedding search lives in SynapseKit. Every backend MUST
/// accommodate a vector workload's STORAGE needs through RowStore:
///   1. vector-payload row round-trip — 32-byte binary + 384-d float32 survive
///      insert→query byte-for-byte;
///   2. bulk hydration at scale — ≥1k vector rows load back fully;
///   3. count and delete over those rows.
pub fn vector_fixtures(backend: &str, factory: &Factory) {
    let storage = factory();
    storage.open(&vector_accommodation_schema()).expect("open");
    let rows = storage.row_store();

    // (1) Vector-payload row round-trip.
    let binary_payload: Vec<u8> = (0..32u8).collect();
    let floats: Vec<f32> = (0..384).map(|i| i as f32 * 0.001 - 0.19).collect();
    let mut float_bytes: Vec<u8> = Vec::with_capacity(384 * 4);
    for f in &floats {
        float_bytes.extend_from_slice(&f.to_le_bytes());
    }

    let round_trip_id = Uuid::new_v4();
    let mut row: BTreeMap<String, TypedValue> = BTreeMap::new();
    row.insert("id".into(), TypedValue::Uuid(round_trip_id));
    row.insert("payload_binary".into(), TypedValue::Blob(binary_payload.clone()));
    row.insert("payload_float32".into(), TypedValue::Blob(float_bytes.clone()));
    row.insert("model_id".into(), TypedValue::Text("MiniLM-L6-v2".into()));
    row.insert("dim".into(), TypedValue::Int(384));
    rows.insert("vector_rows", row).unwrap();

    let fetched = rows
        .query(
            "vector_rows",
            Some(&StoragePredicate::Eq(
                Column::new("vector_rows", "id"),
                TypedValue::Uuid(round_trip_id),
            )),
            &[],
            None,
            None,
        )
        .unwrap();
    assert_eq!(fetched.len(), 1, "{backend}: vector-payload row present");
    assert_eq!(
        fetched[0].get("payload_binary"),
        Some(&TypedValue::Blob(binary_payload)),
        "{backend}: 32-byte binary vector payload round-trips byte-for-byte"
    );
    assert_eq!(
        fetched[0].get("payload_float32"),
        Some(&TypedValue::Blob(float_bytes.clone())),
        "{backend}: 384-d float32 vector payload round-trips byte-for-byte"
    );
    assert_eq!(
        fetched[0].get("dim"),
        Some(&TypedValue::Int(384)),
        "{backend}: vector dimensionality preserved"
    );

    // (2) Bulk hydration at scale: ≥1k vector rows load back fully.
    let bulk_count = 1_000usize;
    for i in 0..bulk_count {
        let payload: Vec<u8> = (0..32u8).map(|b| ((i + b as usize) & 0xFF) as u8).collect();
        let mut r: BTreeMap<String, TypedValue> = BTreeMap::new();
        r.insert("id".into(), TypedValue::Uuid(Uuid::new_v4()));
        r.insert("payload_binary".into(), TypedValue::Blob(payload));
        r.insert("payload_float32".into(), TypedValue::Blob(float_bytes.clone()));
        r.insert("model_id".into(), TypedValue::Text("MiniLM-L6-v2".into()));
        r.insert("dim".into(), TypedValue::Int(384));
        rows.insert("vector_rows", r).unwrap();
    }

    let hydrated = rows.query("vector_rows", None, &[], None, None).unwrap();
    assert_eq!(
        hydrated.len(),
        bulk_count + 1,
        "{backend}: bulk hydration returns all {} vector rows",
        bulk_count + 1
    );
    let widths_ok = hydrated.iter().all(|row| {
        matches!(row.get("payload_binary"), Some(TypedValue::Blob(b)) if b.len() == 32)
            && matches!(row.get("payload_float32"), Some(TypedValue::Blob(f)) if f.len() == 384 * 4)
    });
    assert!(
        widths_ok,
        "{backend}: every hydrated vector row preserves payload widths"
    );

    // (3) Count and delete.
    assert_eq!(
        rows.count("vector_rows", None).unwrap(),
        bulk_count + 1,
        "{backend}: vector-row count"
    );
    rows.delete(
        "vector_rows",
        &StoragePredicate::Eq(
            Column::new("vector_rows", "id"),
            TypedValue::Uuid(round_trip_id),
        ),
    )
    .unwrap();
    assert_eq!(
        rows.count("vector_rows", None).unwrap(),
        bulk_count,
        "{backend}: vector-row count after delete"
    );

    storage.close().unwrap();
}
