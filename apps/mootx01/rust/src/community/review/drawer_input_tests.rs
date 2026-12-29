// codechi:test rit
use super::drawer_input;
use crate::test_support::community::review::drawer;
use locus_kit::adjectives::AdjectiveSensitivity::Normal;

#[test]
fn drawer_input_maps_fields_and_millisecond_dates() {
    let mut row = drawer("record", 1_000, "Subject", "Content", Normal, false);
    row.added_by = "person".into();
    row.tombstoned_at = Some(1_234);
    let input = drawer_input(&row);
    assert_eq!(input.id, "record");
    assert_eq!(input.subject.as_deref(), Some("Subject"));
    assert_eq!(input.content, "Content");
    assert_eq!(input.filed_at, "1970-01-01T00:00:01.000Z");
    assert_eq!(input.tombstoned_at.as_deref(), Some("1970-01-01T00:00:01.234Z"));
    assert_eq!(input.added_by.as_deref(), Some("person"));
    row.subject = None;
    row.tombstoned_at = None;
    let input = drawer_input(&row);
    assert_eq!(input.subject, None);
    assert_eq!(input.tombstoned_at, None);
}
