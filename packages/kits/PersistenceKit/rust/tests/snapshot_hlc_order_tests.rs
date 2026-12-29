// codechi:test rit
// Snapshot ordering and pinning regressions; the separate legacy migration needs its own setup.
use persistence_kit::schema_migrations_seam::inmemory_run_admitted_ladder;
use persistence_kit::{
    gc_pin::{is_pinned, minimum_retainable_hlc},
    inmemory::InMemoryStorage,
    schema::{ColumnDeclaration, Migration, SchemaDeclaration, SchemaOperation, TableDeclaration},
    snapshot_registry::{create_snapshot, list_snapshots, registry_table_declaration},
    Storage, TypedValue,
};
use substrate_types::hlc::HLC;
use uuid::Uuid;
use crate::snapshot_hlc_order_support::{assert_corrupt, cases, insert_corrupt_row, storage};

fn list_snapshots_order(name: &str, a: HLC, b: HLC) {
    let storage = storage();
    let rs = storage.row_store();
    create_snapshot(rs.as_ref(), b, Some("B"), 1_700_000_000, &[]).expect("create B");
    create_snapshot(rs.as_ref(), a, Some("A"), 1_700_000_000, &[]).expect("create A");
    let actual: Vec<_> = list_snapshots(rs.as_ref()).expect("list").into_iter()
        .map(|snapshot| (snapshot.label, snapshot.hlc)).collect();
    assert_eq!(actual, vec![(Some("A".into()), a), (Some("B".into()), b)], "{name}");
}
cases!(list_snapshots_order;
    list_snapshots_two_node: HLC::new(1_700_000_000_000, 1, 2), HLC::new(1_700_000_000_000, 2, 1);
    // 2^41 ms (about 2039) is the next point where present-day milliseconds wrap the packed form's 40 physical bits, so the packed values order the two stamps backwards.
    list_snapshots_post_wrap: HLC::new(2_199_023_255_551, 0, 1), HLC::new(2_199_023_255_552, 0, 1);
);

#[test]
fn list_snapshots_identical_hlc_tie_breaks_by_snapshot_id() {
    let storage = storage();
    let rs = storage.row_store();
    for id in ["snap-z", "snap-a"] {
        rs.insert("snapshot_registry", [
            ("snapshot_id".into(), TypedValue::Text(id.into())),
            ("hlc".into(), TypedValue::Hlc(HLC::new(123, 1, 2))),
            ("label".into(), TypedValue::Null),
            ("created_at".into(), TypedValue::Timestamp(1_700_000_000)),
            ("physical_time".into(), TypedValue::Int(123)),
            ("logical_count".into(), TypedValue::Int(1)),
            ("node_id".into(), TypedValue::Int(2)),
        ].into_iter().collect()).expect("insert registry row");
    }
    let ids: Vec<_> = list_snapshots(rs.as_ref()).expect("list").into_iter()
        .map(|snapshot| snapshot.snapshot_id.raw_value).collect();
    assert_eq!(ids, ["snap-a", "snap-z"]);
}

fn minimum_retainable_hlc_order(name: &str, a: HLC, b: HLC) {
    let storage = storage();
    let rs = storage.row_store();
    create_snapshot(rs.as_ref(), b, None, 1_700_000_000, &[]).expect("create B");
    create_snapshot(rs.as_ref(), a, None, 1_700_000_000, &[]).expect("create A");
    assert_eq!(minimum_retainable_hlc(rs.as_ref()).expect("minimum"), Some(a), "{name}");
}
cases!(minimum_retainable_hlc_order;
    minimum_retainable_hlc_two_node: HLC::new(1_700_000_000_000, 1, 2), HLC::new(1_700_000_000_000, 2, 1);
    // 2^41 ms (about 2039) is the next point where present-day milliseconds wrap the packed form's 40 physical bits, so the packed values order the two stamps backwards.
    minimum_retainable_hlc_post_wrap: HLC::new(2_199_023_255_551, 0, 1), HLC::new(2_199_023_255_552, 0, 1);
);

fn is_pinned_order(name: &str, min: HLC, row: HLC, expected: bool) {
    let storage = storage();
    let rs = storage.row_store();
    create_snapshot(rs.as_ref(), min, None, 1_700_000_000, &[]).expect("create minimum");
    assert_eq!(is_pinned(rs.as_ref(), row).expect("pin"), expected, "{name}");
}
cases!(is_pinned_order;
    is_pinned_two_node_after: HLC::new(1_700_000_000_000, 1, 2), HLC::new(1_700_000_000_000, 2, 1), true;
    is_pinned_two_node_before: HLC::new(1_700_000_000_000, 1, 2), HLC::new(1_700_000_000_000, 0, 3), false;
    // 2^41 ms (about 2039) is the next point where present-day milliseconds wrap the packed form's 40 physical bits, so the packed values order the two stamps backwards.
    is_pinned_post_wrap_after: HLC::new(2_199_023_255_551, 0, 1), HLC::new(2_199_023_255_552, 0, 1), true;
    is_pinned_post_wrap_before: HLC::new(2_199_023_255_551, 0, 1), HLC::new(2_199_023_255_550, 0, 1), false;
);

#[test]
fn pre_change_registry_row_reads_as_zero_and_pins() {
    let storage = InMemoryStorage::with_estate(Uuid::new_v4());
    let legacy = TableDeclaration::new("snapshot_registry", vec![
        ColumnDeclaration::text("snapshot_id"), ColumnDeclaration::hlc("hlc"),
        ColumnDeclaration::text("label").nullable(), ColumnDeclaration::timestamp("created_at"),
    ], vec!["snapshot_id".into()]);
    storage.open(&SchemaDeclaration::new("LegacySnapshotKit", 1, vec![legacy])) .expect("open legacy");
    let rs = storage.row_store();
    rs.insert("snapshot_registry", [
        ("snapshot_id".into(), TypedValue::Text("legacy".into())),
        ("hlc".into(), TypedValue::Hlc(HLC::new(5_000, 1, 2))),
        ("label".into(), TypedValue::Null),
        ("created_at".into(), TypedValue::Timestamp(1_700_000_000)),
    ].into_iter().collect()).expect("insert legacy row");
    let columns: Vec<_> = ["physical_time", "logical_count", "node_id"].into_iter()
        .map(|name| ColumnDeclaration::int(name).with_default(TypedValue::Int(0))).collect();
    let operations = columns.into_iter().map(|column| SchemaOperation::AddColumn {
        table: "snapshot_registry".into(), column,
    }).collect();
    let schema = SchemaDeclaration::new("LegacySnapshotKit", 2, vec![registry_table_declaration()])
        .with_migrations(vec![Migration { from_version: 1, to_version: 2, operations }]);
    inmemory_run_admitted_ladder(&storage, &schema).expect("migrate legacy row");
    assert_eq!(list_snapshots(rs.as_ref()).expect("list")[0].hlc, HLC::new(0, 0, 0));
    assert_eq!(minimum_retainable_hlc(rs.as_ref()).expect("minimum"), Some(HLC::new(0, 0, 0)));
    assert!(is_pinned(rs.as_ref(), HLC::new(1, 0, 0)).expect("pin"));
}

// A valid row and a corrupt row share the registry; the corrupt row throws wherever it sorts, because the minimum reads every row.
fn minimum_retainable_hlc_corrupt_row_throws(name: &str, column: &str, value: TypedValue, stored_text: &str) {
    let storage = storage();
    create_snapshot(storage.row_store().as_ref(), HLC::new(1_700_000_000_000, 1, 2), None, 1_700_000_000, &[])
        .expect("create valid snapshot");
    insert_corrupt_row(&storage, column, value);
    assert_corrupt(name, minimum_retainable_hlc(storage.row_store().as_ref()), column, stored_text);
    assert_corrupt(name, is_pinned(storage.row_store().as_ref(), HLC::new(1, 0, 0)), column, stored_text);
}
cases!(minimum_retainable_hlc_corrupt_row_throws;
    minimum_retainable_hlc_corrupt_physical_text: "physical_time", TypedValue::Text("x".into()), "x";
    minimum_retainable_hlc_corrupt_logical_over_i32: "logical_count", TypedValue::Int(2_147_483_648), "2147483648";
    minimum_retainable_hlc_corrupt_node_under_i32: "node_id", TypedValue::Int(-2_147_483_649), "-2147483649";
    minimum_retainable_hlc_corrupt_snapshot_id_int: "snapshot_id", TypedValue::Int(7), "7";
    minimum_retainable_hlc_corrupt_snapshot_id_null: "snapshot_id", TypedValue::Null, "null";
    minimum_retainable_hlc_corrupt_created_at_text: "created_at", TypedValue::Text("not-a-time".into()), "not-a-time";
    minimum_retainable_hlc_corrupt_created_at_null: "created_at", TypedValue::Null, "null";
);

// A valid row beside the corrupt one: the list returns the error, it does not drop the corrupt row.
fn list_snapshots_corrupt_row_throws(name: &str, column: &str, value: TypedValue, stored_text: &str) {
    let storage = storage();
    create_snapshot(storage.row_store().as_ref(), HLC::new(1_700_000_000_000, 1, 2), None, 1_700_000_000, &[])
        .expect("create valid snapshot");
    insert_corrupt_row(&storage, column, value);
    assert_corrupt(name, list_snapshots(storage.row_store().as_ref()), column, stored_text);
}
cases!(list_snapshots_corrupt_row_throws;
    list_snapshots_corrupt_physical_text: "physical_time", TypedValue::Text("x".into()), "x";
    list_snapshots_corrupt_logical_over_i32: "logical_count", TypedValue::Int(2_147_483_648), "2147483648";
    list_snapshots_corrupt_node_under_i32: "node_id", TypedValue::Int(-2_147_483_649), "-2147483649";
    list_snapshots_undecodable_snapshot_id_int: "snapshot_id", TypedValue::Int(7), "7";
    list_snapshots_undecodable_snapshot_id_null: "snapshot_id", TypedValue::Null, "null";
    list_snapshots_undecodable_created_at_text: "created_at", TypedValue::Text("not-a-time".into()), "not-a-time";
    list_snapshots_undecodable_created_at_int: "created_at", TypedValue::Int(1_700_000_000), "1700000000";
    list_snapshots_undecodable_created_at_integer_text: "created_at", TypedValue::Text("1700000000".into()), "1700000000";
    list_snapshots_undecodable_created_at_null: "created_at", TypedValue::Null, "null";
);
