// codechi:test zit
use super::*;

#[test]
fn wing_summary_fields() {
    let ws = WingSummary::new("Science", 12, 3);
    assert_eq!(ws.name, "Science");
    assert_eq!(ws.drawer_count, 12);
    assert_eq!(ws.room_count, 3);
}

#[test]
fn wing_summary_equality() {
    let a = WingSummary::new("Science", 12, 3);
    let b = WingSummary::new("Science", 12, 3);
    assert_eq!(a, b);
}

#[test]
fn wing_summary_inequality_on_name() {
    let a = WingSummary::new("Science", 12, 3);
    let b = WingSummary::new("History", 12, 3);
    assert_ne!(a, b);
}

#[test]
fn room_summary_fields() {
    let rs = RoomSummary::new("Science", "Chemistry", 5);
    assert_eq!(rs.wing, "Science");
    assert_eq!(rs.name, "Chemistry");
    assert_eq!(rs.drawer_count, 5);
}

#[test]
fn room_summary_equality() {
    let a = RoomSummary::new("Science", "Chemistry", 5);
    let b = RoomSummary::new("Science", "Chemistry", 5);
    assert_eq!(a, b);
}

#[test]
fn room_summary_inequality_on_count() {
    let a = RoomSummary::new("Science", "Chemistry", 5);
    let b = RoomSummary::new("Science", "Chemistry", 6);
    assert_ne!(a, b);
}
