// Real SQLite verifies ordering by the full HLC rather than its packed representation.
use persistence_kit::{
    gc_pin::{is_pinned, minimum_retainable_hlc},
    snapshot_registry::{create_snapshot, list_snapshots},
    Storage, TypedValue,
};
use substrate_types::hlc::HLC;
use crate::sqlite_snapshot_hlc_order_support::{assert_corrupt, cases, storage};

#[test]
fn create_snapshot_stores_created_at_as_iso8601() {
    let storage = storage();
    create_snapshot(storage.row_store().as_ref(), HLC::new(1_000, 1, 0), None, 1_700_000_000, &[])
        .expect("create");
    let db = persistence_kit::sqlite_open_v2(storage.scratch().file("estate.sqlite"), rusqlite::OpenFlags::default()).unwrap().expect("open SQLite");
    let created_at: String = db.query_row("SELECT created_at FROM snapshot_registry", [], |row| row.get(0))
        .expect("read created_at");
    assert_eq!(created_at, "2023-11-14T22:13:20.000Z");
}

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

#[test]
fn minimum_retainable_hlc_corrupt_later_row_throws() {
    let storage = storage();
    let rs = storage.row_store();
    create_snapshot(rs.as_ref(), HLC::new(1_700_000_000_000, 1, 2), None, 1_700_000_000, &[])
        .expect("create valid snapshot");
    rs.insert("snapshot_registry", [
        ("snapshot_id".into(), TypedValue::Text("corrupt".into())),
        ("hlc".into(), TypedValue::Hlc(HLC::new(0, 0, 0))),
        ("label".into(), TypedValue::Null),
        ("created_at".into(), TypedValue::Timestamp(1_700_000_000)),
        ("physical_time".into(), TypedValue::Text("x".into())),
        ("logical_count".into(), TypedValue::Int(0)),
        ("node_id".into(), TypedValue::Int(0)),
    ].into_iter().collect()).expect("insert corrupt registry row");
    assert_corrupt(minimum_retainable_hlc(rs.as_ref()));
    assert_corrupt(is_pinned(rs.as_ref(), HLC::new(1, 0, 0)));
}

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
