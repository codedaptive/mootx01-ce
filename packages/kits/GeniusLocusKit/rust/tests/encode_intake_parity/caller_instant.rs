// codechi:test zit
use genius_locus_kit::WriteMode;

use super::support::FILED_2022;
use crate::encode_intake_support::{capture_frame, provision_glk_estate};

/// The caller's write instant, in epoch milliseconds (2024-03-05T06:07:08.123Z).
const CALLER_NOW: i64 = 1_709_618_828_123;

/// A regular mode-aware capture files the drawer at the caller's `now`, on the
/// returned row and the persisted one; an explicit event time is kept.
#[test]
fn regular_capture_stamps_caller_instant() {
    let (mut coord, handle) = provision_glk_estate();
    let mut frame = capture_frame("caller instant regular capture probe");
    frame.event_time = Some(FILED_2022);
    let drawer = coord
        .capture_with_mode(&handle, frame, CALLER_NOW, WriteMode::Regular)
        .expect("regular capture");
    assert_eq!(drawer.filed_at, CALLER_NOW, "returned filed_at must be the caller's now");
    assert_eq!(drawer.event_time, FILED_2022, "returned event_time must keep the frame's value");
    let stored = coord
        .estate_for(&handle)
        .expect("estate")
        .get_drawer(&drawer.id)
        .expect("read")
        .expect("persisted");
    assert_eq!(stored.filed_at, CALLER_NOW, "persisted filed_at must be the caller's now");
    assert_eq!(stored.event_time, FILED_2022, "persisted event_time must keep the frame's value");
}
