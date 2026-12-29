// codechi:test rit
//! An HLC-typed row column on PostgreSQL round-trips through `HLC::packed()`
//! and `HLC::from_packed`, the layout both ports share (node << 56 | logical
//! << 40 | low 40 bits of physical). The values chosen sit where a different
//! bit split reads back wrong: a negative node id, a logical count above 12
//! bits and a physical time above 16 bits. The SQLite backend's HLC
//! round-trip tests in `sqlite/hlc_roundtrip_tests.rs` pin the same pair.
//!
//! Live only when PERSISTENCEKIT_PG_URL names a scratch server.

use crate::common;

use common::TestDatabase;
use persistence_kit::schema::{ColumnDeclaration, SchemaDeclaration, TableDeclaration};
use persistence_kit::types::TypedValue;
use persistence_kit::{BackendConfiguration, EstateConfiguration, PostgresStorage, Storage};
use std::collections::BTreeMap;
use substrate_types::hlc::HLC;
use uuid::Uuid;

// slow: live PostgreSQL test: it creates a database of its own on the test server, and each new connection incurs a SCRAM login on a SCRAM-configured server.
#[test]
fn hlc_column_round_trips_through_packed() {
    let Some(db) = TestDatabase::from_env("hlc_column_round_trips_through_packed") else {
        return;
    };
    let storage = PostgresStorage::new(EstateConfiguration::new(
        Uuid::new_v4(),
        BackendConfiguration::Postgresql {
            connection_string: db.url().to_string(),
            pool_size: 1,
            connection_timeout_secs: 5.0,
            idle_timeout_secs: 30.0,
        },
    ))
    .expect("construct postgres storage");
    storage
        .open(&SchemaDeclaration::new(
            "PostgresHlcColumn",
            1,
            vec![TableDeclaration::new(
                "hlc_items",
                vec![ColumnDeclaration::text("id"), ColumnDeclaration::hlc("stamp")],
                vec!["id".to_string()],
            )],
        ))
        .expect("open");
    let cases = [
        HLC { physical_time: 1_000_000_000_123, logical_count: 4_097, node_id: -3 },
        HLC { physical_time: 65_537, logical_count: 0, node_id: 127 },
        HLC { physical_time: 0, logical_count: 65_535, node_id: -128 },
    ];
    for (i, h) in cases.iter().enumerate() {
        storage
            .row_store()
            .insert(
                "hlc_items",
                BTreeMap::from([
                    ("id".to_string(), TypedValue::Text(i.to_string())),
                    ("stamp".to_string(), TypedValue::Hlc(*h)),
                ]),
            )
            .unwrap();
    }
    let mut rows = storage.row_store().query("hlc_items", None, &[], None, None).unwrap();
    rows.sort_by_key(|r| format!("{:?}", r.get("id")));
    for (i, h) in cases.iter().enumerate() {
        match rows[i].get("stamp") {
            Some(TypedValue::Hlc(read)) => {
                assert_eq!(read.packed(), h.packed(), "case {i}: the stored value is HLC::packed()");
                assert_eq!(
                    (read.physical_time, read.logical_count, read.node_id),
                    (h.physical_time, h.logical_count, h.node_id),
                    "case {i}: every field reads back"
                );
            }
            other => panic!("case {i}: expected an HLC, got {other:?}"),
        }
    }
    storage.close().unwrap();
}
