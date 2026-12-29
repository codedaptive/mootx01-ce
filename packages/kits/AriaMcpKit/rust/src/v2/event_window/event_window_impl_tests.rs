// codechi:test zit
use super::EventWindow;

/// The overlap of the call window with a lens window, and no overlap.
#[test]
fn intersect_narrows_and_reports_no_overlap() {
    let w = EventWindow { start_millis: Some(100), end_millis: Some(200) };
    assert_eq!(w.intersect(50, 150), Some((100, 150)));
    assert_eq!(w.intersect(150, 300), Some((150, 200)));
    assert_eq!(w.intersect(300, 400), None);
    let open = EventWindow { start_millis: None, end_millis: Some(200) };
    assert_eq!(open.intersect(50, 300), Some((50, 200)));
}
