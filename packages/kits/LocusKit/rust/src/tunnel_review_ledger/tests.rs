// codechi:test rit
use super::*;
use crate::error::LocusKitError;

// Golden fixture, byte-for-byte equal to the Swift test
// `TunnelReviewLedgerTests.goldenFixtureBytes`. This pair of tests is the
// cross-port determinism gate.
const GOLDEN: &str = "{\"endorsements\":[{\"at\":\"2026-08-07T12:00:00Z\",\"by\":\"apple-onboard\",\"tier\":2},{\"at\":\"2026-08-07T12:05:00Z\",\"by\":\"claude\",\"tier\":3}],\"objections\":[{\"at\":\"2026-08-07T12:10:00Z\",\"by\":\"dream-adjudicator@1\",\"tier\":2}],\"reviewedBy\":\"owner\",\"zFuture\":{\"keep\":true}}";

#[test]
fn golden_fixture_bytes() {
    let mut ledger =
        TunnelReviewLedger::parse(Some("{\"zFuture\":{\"keep\":true}}")).unwrap();
    // Recorded out of order on purpose: canonical output must sort.
    ledger.record_endorsement("claude", "2026-08-07T12:05:00Z", 3);
    ledger.record_endorsement("apple-onboard", "2026-08-07T12:00:00Z", 2);
    ledger.record_objection("dream-adjudicator@1", "2026-08-07T12:10:00Z", 2);
    ledger.record_review("owner");
    assert_eq!(ledger.serialized().as_deref(), Some(GOLDEN));
}

#[test]
fn round_trip_preserves_unknown_keys_and_content() {
    let parsed = TunnelReviewLedger::parse(Some(GOLDEN)).unwrap();
    assert_eq!(parsed.serialized().as_deref(), Some(GOLDEN));
    assert_eq!(parsed.distinct_endorser_count(), 2);
    assert!(parsed.is_contested_evidence());
    assert_eq!(parsed.reviewed_by.as_deref(), Some("owner"));
    assert_eq!(parsed.latest_activity_iso(), Some("2026-08-07T12:10:00Z"));
}

#[test]
fn empty_and_none_parse_to_empty_ledger_and_serialize_to_none() {
    assert_eq!(TunnelReviewLedger::parse(None).unwrap().serialized(), None);
    assert_eq!(
        TunnelReviewLedger::parse(Some("  ")).unwrap().serialized(),
        None
    );
}

#[test]
fn endorsement_is_idempotent_per_endorser() {
    let mut ledger = TunnelReviewLedger::new();
    assert!(ledger.record_endorsement("claude", "2026-08-07T12:00:00Z", 2));
    // Same endorser again: one vote, timestamp updates, returns false.
    assert!(!ledger.record_endorsement("claude", "2026-08-07T13:00:00Z", 2));
    assert_eq!(ledger.distinct_endorser_count(), 1);
    assert_eq!(ledger.endorsements[0].at_iso, "2026-08-07T13:00:00Z");
}

#[test]
fn malformed_ext_fails_loud() {
    assert!(matches!(
        TunnelReviewLedger::parse(Some("not json {")),
        Err(LocusKitError::InvalidContent(_))
    ));
    assert!(matches!(
        TunnelReviewLedger::parse(Some("[1,2]")),
        Err(LocusKitError::InvalidContent(_))
    ));
    assert!(matches!(
        TunnelReviewLedger::parse(Some("{\"endorsements\":\"nope\"}")),
        Err(LocusKitError::InvalidContent(_))
    ));
    assert!(matches!(
        TunnelReviewLedger::parse(Some("{\"reviewedBy\":7}")),
        Err(LocusKitError::InvalidContent(_))
    ));
}

/// A review time written through the shared whole-second codec lands in
/// the canonical JSON in the ledger's form, floored to the second.
#[test]
fn review_time_through_the_shared_whole_second_codec() {
    let at = persistence_kit::timestamp::format_iso8601_whole_seconds(1_700_000_000_123);
    let mut ledger = TunnelReviewLedger::new();
    ledger.record_endorsement("claude", &at, 3);
    assert_eq!(
        ledger.serialized().as_deref(),
        Some("{\"endorsements\":[{\"at\":\"2023-11-14T22:13:20Z\",\"by\":\"claude\",\"tier\":3}]}")
    );
}

#[test]
fn string_escaping_matches_contract() {
    let mut ledger = TunnelReviewLedger::new();
    ledger.record_review("a\"b\\c\nd\u{01}");
    assert_eq!(
        ledger.serialized().as_deref(),
        Some("{\"reviewedBy\":\"a\\\"b\\\\c\\nd\\u0001\"}")
    );
}
