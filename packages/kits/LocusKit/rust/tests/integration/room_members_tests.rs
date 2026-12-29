// codechi:test integration
use super::room_members_fixture::Fixture;
use locus_kit::estate_verbs::RoomMember;

#[test]
fn room_members_projection_and_membership() {
    let fixture = Fixture::new();
    let members = fixture.estate.room_members("w", "study").unwrap();
    assert_eq!(members, vec![
        RoomMember { drawer_id: "00000000-0000-0000-0000-00000000000A".into(), chest_id: fixture.room.clone(), state: 0, tier: 0 },
        RoomMember { drawer_id: "00000000-0000-0000-0000-00000000000a".into(), chest_id: fixture.room.clone(), state: 1, tier: 16 },
        RoomMember { drawer_id: "00000000-0000-0000-0000-00000000000b".into(), chest_id: fixture.chest.clone(), state: 33, tier: 49 },
        RoomMember { drawer_id: "00000000-0000-0000-0000-00000000000C".into(), chest_id: fixture.chest.clone(), state: 2, tier: 30 },
    ]);
    let reads = fixture.reads.lock().unwrap();
    let drawer_reads: Vec<_> = reads.iter().filter(|(table, ..)| table == "drawers").collect();
    assert!(!drawer_reads.is_empty());
    for (_, columns, order, _) in drawer_reads {
        let mut columns = columns.clone();
        columns.sort();
        assert_eq!(columns, ["adjectiveBitmap", "id", "parent_node_id"]);
        assert!(!order.iter().any(|column| column == "content"));
    }
}

#[test]
fn room_members_skips_corrupt_live_row() {
    use persistence_kit::{Column, StoragePredicate, TypedValue};

    let fixture = Fixture::new();
    let changed = fixture.rows.update(
        "drawers",
        [("adjectiveBitmap".into(), TypedValue::Text("invalid-bitmap".into()))].into(),
        &StoragePredicate::Eq(Column::new("drawers", "id"), TypedValue::Text("00000000-0000-0000-0000-00000000000a".into())),
    ).unwrap();
    assert_eq!(changed, 1);
    let members = fixture.estate.room_members("w", "study").unwrap();
    assert_eq!(members.iter().map(|m| m.drawer_id.as_str()).collect::<Vec<_>>(), [
        "00000000-0000-0000-0000-00000000000A",
        "00000000-0000-0000-0000-00000000000b",
        "00000000-0000-0000-0000-00000000000C",
    ]);
    let reads = fixture.reads.lock().unwrap();
    assert_eq!(reads.iter().filter(|(table, ..)| table == "drawers").map(|r| r.3).sum::<usize>(), 1);
}

#[test]
fn room_members_empty_or_absent() {
    let fixture = Fixture::new();
    for (wing, room) in [("w", "empty"), ("w", "absent"), ("absent", "study")] {
        assert!(fixture.estate.room_members(wing, room).unwrap().is_empty(), "{wing}/{room}");
    }
}
