// codechi:test rit
//! Replication tests: generated columns, hydrate, the schema gate and the returned cursor.

use super::support::{make_audit_event, make_storage, synthetic_schema};
use crate::audit_log::AuditEvent;
use crate::inmemory::InMemoryStorage;
use crate::replication::{flush, hydrate, ReplicationError};
use crate::storage::Storage;
use crate::types::TypedValue;
use std::collections::BTreeMap;
use substrate_types::hlc::HLC;
use uuid::Uuid;

// ── §9.4 Generated-column safety ──────────────────────────────────────

/// §9.4 — The replication primitive must NOT write generated columns;
/// destination computes them correctly from base columns.
#[test]
fn generated_column_not_written_destination_computes_correctly() {
    let schema = synthetic_schema();
    let source = make_storage(&schema);

    // adjective_bitmap = 0b1101 → state_cluster = 0b1101 & 0xF = 13
    let adjective_bitmap: i64 = 0b1101;
    let expected_state_cluster: i64 = adjective_bitmap & 0xF;

    let item_id = Uuid::new_v4();
    let mut item_values: BTreeMap<String, TypedValue> = BTreeMap::new();
    item_values.insert("id".into(), TypedValue::Uuid(item_id));
    item_values.insert(
        "adjective_bitmap".into(),
        TypedValue::Bitmap(adjective_bitmap),
    );
    item_values.insert("payload".into(), TypedValue::Blob(vec![0xCA, 0xFE]));
    item_values.insert("tombstoned_at".into(), TypedValue::Null);
    source
        .row_store()
        .upsert("items", item_values, &["id".to_string()])
        .expect("upsert failed");

    let destination = make_storage(&schema);
    flush(&source, &destination, &schema).expect("flush failed");

    let dst_rows = destination
        .row_store()
        .query("items", None, &[], None, None)
        .expect("query failed");
    assert_eq!(dst_rows.len(), 1);

    // Generated column must be present and computed correctly by destination.
    let state_cluster = dst_rows[0].values.get("state_cluster");
    assert_eq!(
        state_cluster,
        Some(&TypedValue::Int(expected_state_cluster)),
        "state_cluster should be {}, got {:?}",
        expected_state_cluster,
        state_cluster
    );
}

// ── §9 Hydrate convenience ────────────────────────────────────────────

/// hydrate() is the inverse of flush(): it replicates from a durable
/// source (here simulated with InMemory) into a fresh InMemory target.
#[test]
fn hydrate_mirrors_flush() {
    let schema = synthetic_schema();
    let durable = make_storage(&schema);
    let item_id = Uuid::new_v4();

    let mut item_values: BTreeMap<String, TypedValue> = BTreeMap::new();
    item_values.insert("id".into(), TypedValue::Uuid(item_id));
    item_values.insert("adjective_bitmap".into(), TypedValue::Bitmap(0b1111));
    item_values.insert(
        "payload".into(),
        TypedValue::Blob(vec![0xAB, 0xCD, 0xEF]),
    );
    item_values.insert("tombstoned_at".into(), TypedValue::Null);
    durable
        .row_store()
        .upsert("items", item_values, &["id".to_string()])
        .expect("upsert failed");

    let restored = make_storage(&schema);
    let cursor = hydrate(&restored, &durable, &schema).expect("hydrate failed");

    assert_eq!(cursor.rows_written, 1);

    let restored_items = restored
        .row_store()
        .query("items", None, &[], None, None)
        .expect("query failed");
    assert_eq!(restored_items.len(), 1);
    assert_eq!(
        restored_items[0].values.get("id"),
        Some(&TypedValue::Uuid(item_id))
    );
}

// ── Schema gate ───────────────────────────────────────────────────────

/// Schema gate rejects when versions differ.
#[test]
fn schema_gate_rejects_version_mismatch() {
    let schema_v1 = synthetic_schema();
    let mut schema_v2 = schema_v1.clone();
    schema_v2.version = 2;

    let source = make_storage(&schema_v1);
    let dest_v2 = InMemoryStorage::with_estate(Uuid::new_v4());
    dest_v2.open(&schema_v2).expect("open v2");

    let result = flush(&source, &dest_v2, &schema_v1);
    assert!(
        matches!(result, Err(ReplicationError::SchemaMismatch { .. })),
        "expected SchemaMismatch"
    );
}

// ── Empty source ──────────────────────────────────────────────────────

/// Empty source produces zero counts and nil watermark.
#[test]
fn empty_source_produces_empty_cursor() {
    let schema = synthetic_schema();
    let source = make_storage(&schema);
    let dest = make_storage(&schema);
    let cursor = flush(&source, &dest, &schema).expect("flush failed");
    assert_eq!(cursor.rows_written, 0);
    assert_eq!(cursor.audit_events_written, 0);
    assert_eq!(cursor.hlc_watermark, None);
}

// ── HLC watermark ─────────────────────────────────────────────────────

/// The watermark must be the maximum HLC across rows and audit events.
#[test]
fn hlc_watermark_tracks_maximum() {
    let schema = synthetic_schema();
    let source = make_storage(&schema);
    let estate_id = source.configuration().estate_id;

    let topic_id = Uuid::new_v4();
    // Insert events with known HLCs.
    let hlc_low = HLC::new(100, 0, 0);
    let hlc_high = HLC::new(500, 0, 0);

    let mut ev1: BTreeMap<String, TypedValue> = BTreeMap::new();
    ev1.insert("topic_id".into(), TypedValue::Uuid(topic_id));
    ev1.insert("seq".into(), TypedValue::Int(1));
    ev1.insert("hlc_stamp".into(), TypedValue::Hlc(hlc_low));
    ev1.insert("content".into(), TypedValue::Text("a".into()));
    source
        .row_store()
        .upsert(
            "events",
            ev1,
            &["topic_id".to_string(), "seq".to_string()],
        )
        .unwrap();

    let mut ev2: BTreeMap<String, TypedValue> = BTreeMap::new();
    ev2.insert("topic_id".into(), TypedValue::Uuid(topic_id));
    ev2.insert("seq".into(), TypedValue::Int(2));
    ev2.insert("hlc_stamp".into(), TypedValue::Hlc(hlc_high));
    ev2.insert("content".into(), TypedValue::Text("b".into()));
    source
        .row_store()
        .upsert(
            "events",
            ev2,
            &["topic_id".to_string(), "seq".to_string()],
        )
        .unwrap();

    // Audit event with an even higher HLC.
    let hlc_audit_max = HLC::new(2_000, 0, 0);
    let audit_event = make_audit_event(estate_id, Uuid::new_v4(), 2_000);
    // Inject the known-high HLC directly since make_audit_event uses fixed times.
    let audit_event_high = AuditEvent {
        hlc: hlc_audit_max,
        ..audit_event
    };
    source.audit_log().append(audit_event_high).unwrap();

    let dest = make_storage(&schema);
    let cursor = flush(&source, &dest, &schema).unwrap();

    assert_eq!(cursor.hlc_watermark, Some(hlc_audit_max));
}
