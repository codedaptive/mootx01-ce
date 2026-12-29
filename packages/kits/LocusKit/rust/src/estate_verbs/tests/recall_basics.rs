// codechi:test zit
use super::support::*;

// --- recall ---

#[test]
fn recall_returns_captured_drawers() {
    let estate = make_estate();
    basic_capture(&estate, "alpha", "den");
    basic_capture(&estate, "beta", "den");
    let frame = RecallFrame::new(vec![
        Filter::InRoom("den".to_string()),
        Filter::CurrentlyBelieve,
        Filter::Unconfirmed,
    ]);
    let stream = estate.recall(frame, 1_700_000_002);
    let rows = stream.collect_all();
    assert_eq!(rows.len(), 2);
}

#[test]
fn recall_excludes_withdrawn_drawers() {
    let estate = make_estate();
    basic_capture(&estate, "live", "hall");
    let d2 = basic_capture(&estate, "gone", "hall");
    estate.withdraw(&d2.id, None, 1_700_000_003).unwrap();

    // .full hydration so the content body is returned — a .structured
    // recall correctly returns content == "" (spec § 7.3),
    // which would defeat the content assertion below.
    let mut frame = RecallFrame::new(vec![
        Filter::InRoom("hall".to_string()),
        Filter::CurrentlyBelieve,
        Filter::Unconfirmed,
    ]);
    frame.hydration_level = HydrationLevel::Full;
    let stream = estate.recall(frame, 1_700_000_004);
    let rows = stream.collect_all();
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].content, "live");
}
