// codechi:test rit
use locus_kit::inventory_snapshot_decode::{
    decode_drawer_row, decode_inventory_snapshot, decode_node_row, InventorySnapshotDecodeError,
};
use persistence_kit::types::{StorageRow, TypedValue};
use uuid::Uuid;

fn node(id: Uuid, parent: Option<Uuid>, name: &str, depth: i64) -> StorageRow {
    StorageRow::from_pairs([
        ("id", TypedValue::Text(id.to_string())),
        ("parent_id", parent.map(|value| TypedValue::Text(value.to_string())).unwrap_or(TypedValue::Null)),
        ("display_name", TypedValue::Text(name.to_string())),
        ("lookup_name", TypedValue::Text(name.to_lowercase())),
        ("depth", TypedValue::Int(depth)),
        ("lifecycle", TypedValue::Int(0)),
    ])
}

fn tombstoned_node(id: Uuid, parent: Option<Uuid>, name: &str, depth: i64) -> StorageRow {
    let mut row = node(id, parent, name, depth);
    row.values.insert("lifecycle".to_owned(), TypedValue::Int(1));
    row.values.insert("tombstoned_hlc".to_owned(), TypedValue::Int(1));
    row.values.insert("tombstoned_at".to_owned(), TypedValue::Timestamp(1_700_000_001));
    row
}

fn drawer(id: &str, room: Uuid) -> StorageRow {
    StorageRow::from_pairs([
        ("id", TypedValue::Text(id.to_string())),
        ("lineageID", TypedValue::Text("00000000-0000-4000-8000-000000000010".to_string())),
        ("parent_node_id", TypedValue::Text(room.to_string())),
        ("filedAt", TypedValue::Timestamp(1_700_000_000)),
        ("eventTime", TypedValue::Timestamp(1_700_000_000)),
        ("tombstonedAt", TypedValue::Null),
        ("provenance", TypedValue::Bitmap(0)),
        ("adjectiveBitmap", TypedValue::Bitmap(16 << 6)),
        ("subject", TypedValue::Null),
    ])
}

#[test]
fn required_date_cells() {
    for column in ["filedAt", "eventTime"] {
        for (label, cell, expected) in [
            ("timestamp", Some(TypedValue::Timestamp(1_700_000_000)), Ok(1_700_000_000)),
            ("iso", Some(TypedValue::Text("2026-01-02T03:04:05.678Z".to_owned())), Ok(1_767_323_045_678)),
            ("empty", Some(TypedValue::Text(String::new())), Err("invalid")),
            ("non_iso", Some(TypedValue::Text("not-a-date".to_owned())), Err("invalid")),
            ("null", Some(TypedValue::Null), Err("invalid")),
            ("absent", None, Err("missing")),
        ] {
            let mut row = drawer("drawer-1", Uuid::from_u128(3));
            match cell {
                Some(value) => { row.values.insert(column.to_owned(), value); }
                None => { row.values.remove(column); }
            }
            let result = decode_drawer_row(&row).map(|value| {
                if column == "filedAt" { value.filed_at } else { value.event_time }
            });
            match expected {
                Ok(value) => assert_eq!(result, Ok(value), "{column} {label}"),
                Err("invalid") => assert!(matches!(result, Err(InventorySnapshotDecodeError::InvalidValue { table: "drawers", column: actual, .. }) if actual == column), "{column} {label}: {result:?}"),
                Err("missing") => assert!(matches!(result, Err(InventorySnapshotDecodeError::MissingColumn { table: "drawers", column: actual }) if actual == column), "{column} {label}: {result:?}"),
                _ => unreachable!(),
            }
        }
    }
}

#[test]
fn optional_date_cells() {
    for column in ["tombstonedAt", "tombstoned_at"] {
        for (label, cell, expected) in [
            ("absent", None, None),
            ("null", Some(TypedValue::Null), None),
            ("timestamp", Some(TypedValue::Timestamp(1_700_000_000)), Some(1_700_000_000)),
            ("iso", Some(TypedValue::Text("2026-01-02T03:04:05.678Z".to_owned())), Some(1_767_323_045_678)),
            ("empty", Some(TypedValue::Text(String::new())), None),
            ("non_iso", Some(TypedValue::Text("not-a-date".to_owned())), None),
        ] {
            let mut row = if column == "tombstonedAt" {
                drawer("drawer-1", Uuid::from_u128(3))
            } else if expected.is_some() {
                tombstoned_node(Uuid::from_u128(1), None, "Estate", 0)
            } else {
                node(Uuid::from_u128(1), None, "Estate", 0)
            };
            match cell {
                Some(value) => { row.values.insert(column.to_owned(), value); }
                None => { row.values.remove(column); }
            }
            let result = if column == "tombstonedAt" {
                decode_drawer_row(&row).map(|value| value.tombstoned_at)
            } else {
                decode_node_row(&row).map(|value| value.tombstoned_at)
            };
            assert_eq!(result, Ok(expected), "{column} {label}");
        }
    }
}

#[test]
fn decodes_verified_active_drawer_room_wing_root_chain() {
    let root = Uuid::from_u128(1);
    let wing = Uuid::from_u128(2);
    let room = Uuid::from_u128(3);
    let entries = decode_inventory_snapshot(
        &[drawer("drawer-1", room)],
        &[node(root, None, "Estate", 0), node(wing, Some(root), "Wing", 1), node(room, Some(wing), "Room", 2)],
    )
    .unwrap();

    assert_eq!(entries.len(), 1);
    assert_eq!(entries[0].room, "Room");
    assert_eq!(entries[0].wing, "Wing");
    assert_eq!(entries[0].root, "Estate");
    assert!(entries[0].drawer.is_eligible());
    assert!(entries[0].drawer.is_bulk_visible());
}

#[test]
fn a_drawer_in_a_chest_reports_its_room_wing_and_root() {
    // ADR-026: a chest (depth 3) is internal; the proven chain is still room, wing, root.
    let root = Uuid::from_u128(1);
    let wing = Uuid::from_u128(2);
    let room = Uuid::from_u128(3);
    let chest = Uuid::from_u128(4);
    let entries = decode_inventory_snapshot(
        &[drawer("drawer-1", chest)],
        &[
            node(root, None, "Estate", 0),
            node(wing, Some(root), "Wing", 1),
            node(room, Some(wing), "Room", 2),
            node(chest, Some(room), &"0".repeat(128), 3),
        ],
    )
    .unwrap();
    assert_eq!(entries.len(), 1);
    assert_eq!(entries[0].room, "Room");
    assert_eq!(entries[0].wing, "Wing");
    assert_eq!(entries[0].root, "Estate");
}

#[test]
fn rejects_reserved_sensitivity_instead_of_defaulting_to_normal() {
    let root = Uuid::from_u128(1);
    let wing = Uuid::from_u128(2);
    let room = Uuid::from_u128(3);
    let mut corrupt = drawer("drawer-1", room);
    corrupt.values.insert("adjectiveBitmap".to_string(), TypedValue::Bitmap(1 << 6));

    assert!(matches!(
        decode_inventory_snapshot(
            &[corrupt],
            &[node(root, None, "Estate", 0), node(wing, Some(root), "Wing", 1), node(room, Some(wing), "Room", 2)],
        ),
        Err(InventorySnapshotDecodeError::InvalidValue { table: "drawers", column: "adjectiveBitmap", .. })
    ));
}

#[test]
fn rejects_wrong_wing_depth_instead_of_projecting_names() {
    let root = Uuid::from_u128(1);
    let wing = Uuid::from_u128(2);
    let room = Uuid::from_u128(3);

    assert!(matches!(
        decode_inventory_snapshot(
            &[drawer("drawer-1", room)],
            &[node(root, None, "Estate", 0), node(wing, Some(root), "Wing", 2), node(room, Some(wing), "Room", 2)],
        ),
        Err(InventorySnapshotDecodeError::InvalidAncestry { .. })
    ));
}

/// An unset (empty) lineage decodes to the drawer's own row key on every
/// snapshot, never a minted random identity (LOCUSKIT_SPEC, Unset lineage on
/// decode); a lineage that is neither empty nor a UUID is refused.
#[test]
fn decodes_an_empty_lineage_to_the_drawers_row_key_and_refuses_a_non_uuid_one() {
    let root = Uuid::from_u128(1);
    let wing = Uuid::from_u128(2);
    let room = Uuid::from_u128(3);
    let nodes = [
        node(root, None, "Estate", 0),
        node(wing, Some(root), "Wing", 1),
        node(room, Some(wing), "Room", 2),
    ];
    let id = "00000000-0000-4000-8000-0000000000d1";
    let mut unset = drawer(id, room);
    unset.values.insert("lineageID".to_string(), TypedValue::Text(String::new()));
    let first = decode_inventory_snapshot(&[unset.clone()], &nodes).unwrap();
    let second = decode_inventory_snapshot(&[unset], &nodes).unwrap();
    assert_eq!(first[0].drawer.lineage_id, persistence_kit::row_key_derivation::deterministic_row_key(id));
    assert_eq!(first[0].drawer.lineage_id, second[0].drawer.lineage_id, "the same lineage on every snapshot");

    let mut corrupt = drawer(id, room);
    corrupt.values.insert("lineageID".to_string(), TypedValue::Text("not-a-uuid".to_string()));
    assert!(matches!(
        decode_inventory_snapshot(&[corrupt], &nodes),
        Err(InventorySnapshotDecodeError::InvalidValue { table: "drawers", column: "lineageID", .. })
    ));
}

#[test]
fn accepts_unrelated_wing_and_room_tombstones_while_validating_live_ancestry() {
    let root = Uuid::from_u128(1);
    let wing = Uuid::from_u128(2);
    let room = Uuid::from_u128(3);
    let retired_wing = Uuid::from_u128(4);
    let retired_room = Uuid::from_u128(5);

    let entries = decode_inventory_snapshot(
        &[drawer("drawer-1", room)],
        &[
            node(root, None, "Estate", 0),
            node(wing, Some(root), "Wing", 1),
            node(room, Some(wing), "Room", 2),
            tombstoned_node(retired_wing, Some(root), "Retired Wing", 1),
            tombstoned_node(retired_room, Some(retired_wing), "Retired Room", 2),
        ],
    )
    .expect("unrelated historical tombstones must not break current inventory");

    assert_eq!(entries.len(), 1);
    assert_eq!(entries[0].wing, "Wing");
    assert_eq!(entries[0].room, "Room");
}
