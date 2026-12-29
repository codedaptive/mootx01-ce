// codechi:test zut
//! Tests of the temporal recall `from` / `to` bound normalisation.
use super::temporal_bound::temporal_bound;

/// Temporal recall's from/to: a real date-only passes through, an instant
/// is handed down in UTC with its offset applied.
#[test]
fn temporal_bounds_are_normalized_to_the_utc_second_shape() {
    let bound = |raw: Option<&str>, key: &str| temporal_bound(raw, key).ok().flatten();
    assert_eq!(bound(Some("2026-10-05"), "from").as_deref(), Some("2026-10-05"));
    assert_eq!(bound(Some("2026-10-05T10:00:00+05:00"), "from").as_deref(), Some("2026-10-05T05:00:00Z"));
    assert_eq!(bound(Some("2026-10-05T23:30:00-01:00"), "to").as_deref(), Some("2026-10-06T00:30:00Z"));
    assert_eq!(bound(None, "to"), None);
    assert!(temporal_bound(Some("2020-02-30"), "from").is_err());
}
