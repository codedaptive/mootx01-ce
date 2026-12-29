// codechi:test zit
use super::*;

fn sample() -> DiaryEntry {
    DiaryEntry::new(
        "d-1".to_string(),
        "skippy".to_string(),
        "session note".to_string(),
        "session-2026-05-23".to_string(),
        "wing_skippy".to_string(),
        "diary".to_string(),
        1_700_000_000,
        "test-v1".to_string(),
    )
}

#[test]
fn defaults_match_swift_initializer() {
    let e = sample();
    assert_eq!(e.operational_bitmap, 0);
    assert_eq!(e.tombstoned_at, None);
    assert_eq!(e.removed_by_batch, None);
}

#[test]
fn fields_round_trip() {
    let mut e = sample();
    e.operational_bitmap = 0xFF;
    e.tombstoned_at = Some(1_700_001_000);
    e.removed_by_batch = Some("b-1".to_string());

    let cloned = e.clone();
    assert_eq!(cloned, e);
}

#[test]
fn equality_is_field_wise() {
    let e1 = sample();
    let mut e2 = sample();
    assert_eq!(e1, e2);
    e2.entry = "different".to_string();
    assert_ne!(e1, e2);
}
