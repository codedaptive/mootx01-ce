// codechi:test zut
//! Tests for `epoch_secs_to_iso8601`.

use super::epoch_secs_to_iso8601;

/// The dreaming window bound keeps the instant's millisecond, in the form
/// `recall_trace.recalledAt` is stored in (LOCUSKIT_SPEC I-7).
#[test]
fn epoch_secs_to_iso8601_keeps_the_millisecond() {
    assert_eq!(epoch_secs_to_iso8601(1_700_000_000.0), "2023-11-14T22:13:20.000Z");
    assert_eq!(epoch_secs_to_iso8601(1_700_000_000.25), "2023-11-14T22:13:20.250Z");
}
