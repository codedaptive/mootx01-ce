// codechi:test rit
//! Replication tests: round-trip identity, idempotence and atomicity of a flush.

use super::support::{make_audit_event, make_storage, synthetic_schema};
use crate::inmemory::InMemoryStorage;
use crate::replication::{flush, ReplicationError};
use crate::schema::SchemaDeclaration;
use crate::storage::Storage;
use crate::types::TypedValue;
use std::collections::BTreeMap;
use substrate_types::hlc::HLC;
use uuid::Uuid;

// ── §9.1 Round-trip identity (InMemory → InMemory) ──────────────────

/// §9.1 — Fill source → flush to destination → verify projected-state equality.
#[test]
fn round_trip_identity_in_memory_to_in_memory() {
    let schema = synthetic_schema();
    let source = make_storage(&schema);
    let estate_id = source.configuration().estate_id;

    // Insert a live item row.
    let item_id = Uuid::new_v4();
    let mut item_values: BTreeMap<String, TypedValue> = BTreeMap::new();
    item_values.insert("id".into(), TypedValue::Uuid(item_id));
    item_values.insert("adjective_bitmap".into(), TypedValue::Bitmap(0b0101));
    item_values.insert("payload".into(), TypedValue::Blob(vec![0xDE, 0xAD]));
    item_values.insert("tombstoned_at".into(), TypedValue::Null);
    source
        .row_store()
        .upsert("items", item_values, &["id".to_string()])
        .expect("upsert failed");

    // Insert an append-only event (composite PK).
    let topic_id = Uuid::new_v4();
    let hlc = HLC::new(1_000, 0, 1);
    let mut event_values: BTreeMap<String, TypedValue> = BTreeMap::new();
    event_values.insert("topic_id".into(), TypedValue::Uuid(topic_id));
    event_values.insert("seq".into(), TypedValue::Int(1));
    event_values.insert("hlc_stamp".into(), TypedValue::Hlc(hlc));
    event_values.insert("content".into(), TypedValue::Text("first event".into()));
    source
        .row_store()
        .upsert(
            "events",
            event_values,
            &["topic_id".to_string(), "seq".to_string()],
        )
        .expect("upsert event failed");

    // Append an audit event.
    let audit_event = make_audit_event(estate_id, item_id, 1_000);
    source
        .audit_log()
        .append(audit_event.clone())
        .expect("audit append failed");

    // Flush to destination.
    let destination = make_storage(&schema);
    let cursor = flush(&source, &destination, &schema).expect("flush failed");

    assert_eq!(cursor.rows_written, 2); // 1 item + 1 event
    assert_eq!(cursor.audit_events_written, 1);
    assert!(cursor.hlc_watermark.is_some());

    // Verify items table.
    let dst_items = destination
        .row_store()
        .query("items", None, &[], None, None)
        .expect("query items failed");
    assert_eq!(dst_items.len(), 1);
    assert_eq!(dst_items[0].values.get("id"), Some(&TypedValue::Uuid(item_id)));
    assert_eq!(
        dst_items[0].values.get("adjective_bitmap"),
        Some(&TypedValue::Bitmap(0b0101))
    );
    assert_eq!(
        dst_items[0].values.get("payload"),
        Some(&TypedValue::Blob(vec![0xDE, 0xAD]))
    );

    // Generated column must be present and computed correctly.
    // state_cluster = 0b0101 & 0xF = 5
    assert_eq!(
        dst_items[0].values.get("state_cluster"),
        Some(&TypedValue::Int(5))
    );

    // Verify events table.
    let dst_events = destination
        .row_store()
        .query("events", None, &[], None, None)
        .expect("query events failed");
    assert_eq!(dst_events.len(), 1);
    assert_eq!(
        dst_events[0].values.get("topic_id"),
        Some(&TypedValue::Uuid(topic_id))
    );
    assert_eq!(dst_events[0].values.get("seq"), Some(&TypedValue::Int(1)));
    assert_eq!(
        dst_events[0].values.get("hlc_stamp"),
        Some(&TypedValue::Hlc(hlc))
    );
    assert_eq!(
        dst_events[0].values.get("content"),
        Some(&TypedValue::Text("first event".into()))
    );

    // Verify audit log.
    let dst_audit = destination
        .audit_log()
        .iterate(None, None, usize::MAX)
        .expect("iterate audit failed");
    assert_eq!(dst_audit.len(), 1);
    assert_eq!(dst_audit[0].event_id, audit_event.event_id);
}

// ── §9.2 Idempotence ─────────────────────────────────────────────────

/// §9.2 — Second flush with no change must not create duplicate rows.
#[test]
fn idempotence_second_flush_writes_no_new_rows() {
    let schema = synthetic_schema();
    let source = make_storage(&schema);
    let estate_id = source.configuration().estate_id;
    let item_id = Uuid::new_v4();

    let mut item_values: BTreeMap<String, TypedValue> = BTreeMap::new();
    item_values.insert("id".into(), TypedValue::Uuid(item_id));
    item_values.insert("adjective_bitmap".into(), TypedValue::Bitmap(0b1010));
    item_values.insert("payload".into(), TypedValue::Blob(vec![0xFF]));
    item_values.insert("tombstoned_at".into(), TypedValue::Null);
    source
        .row_store()
        .upsert("items", item_values, &["id".to_string()])
        .expect("upsert failed");

    let audit_event = make_audit_event(estate_id, item_id, 2_000);
    source
        .audit_log()
        .append(audit_event)
        .expect("audit append failed");

    let destination = make_storage(&schema);

    // First flush.
    let first = flush(&source, &destination, &schema).expect("first flush failed");
    assert_eq!(first.rows_written, 1);
    assert_eq!(first.audit_events_written, 1);

    // Second flush.
    let second = flush(&source, &destination, &schema).expect("second flush failed");
    assert_eq!(second.rows_written, 1); // primitive still touches 1 row

    // Destination must have exactly 1 row (not duplicated).
    let count = destination
        .row_store()
        .count("items", None)
        .expect("count failed");
    assert_eq!(count, 1, "second flush must not duplicate rows");

    let audit_count = destination
        .audit_log()
        .count()
        .expect("audit count failed");
    assert_eq!(audit_count, 1, "second flush must not duplicate audit events");
}

// ── §9.3 Atomicity ───────────────────────────────────────────────────

/// §9.3 — Schema-gate failure throws before writing any rows.
#[test]
fn atomicity_schema_gate_failure_leaves_destination_unchanged() {
    let schema_v1 = synthetic_schema(); // version 1

    let wrong_schema = SchemaDeclaration {
        kit_id: schema_v1.kit_id.clone(),
        version: 99,
        tables: schema_v1.tables.clone(),
        indices: vec![],
        migrations: vec![],
    };

    let source = make_storage(&schema_v1);
    // Destination opened at a different version.
    let estate_id = Uuid::new_v4();
    let destination = InMemoryStorage::with_estate(estate_id);
    destination.open(&wrong_schema).expect("open wrong schema");

    // Insert a row in source.
    let item_id = Uuid::new_v4();
    let mut item_values: BTreeMap<String, TypedValue> = BTreeMap::new();
    item_values.insert("id".into(), TypedValue::Uuid(item_id));
    item_values.insert("adjective_bitmap".into(), TypedValue::Bitmap(0));
    item_values.insert("payload".into(), TypedValue::Blob(vec![]));
    item_values.insert("tombstoned_at".into(), TypedValue::Null);
    source
        .row_store()
        .upsert("items", item_values, &["id".to_string()])
        .expect("upsert failed");

    let result = flush(&source, &destination, &schema_v1);
    assert!(
        matches!(result, Err(ReplicationError::SchemaMismatch { .. })),
        "expected SchemaMismatch, got {:?}",
        result
    );

    // Destination must have 0 audit events (audit table always present).
    let audit_count = destination.audit_log().count().expect("audit count");
    assert_eq!(
        audit_count,
        0,
        "destination must be empty after schema gate failure"
    );
}
