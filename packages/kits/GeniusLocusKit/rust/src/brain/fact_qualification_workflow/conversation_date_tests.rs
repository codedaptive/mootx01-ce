// codechi:test zut
// brain/fact_qualification_workflow/conversation_date_tests.rs — unit tests of
// the conversation date form.

/// The same instant gives the same string in both ports.
#[test]
fn conversation_date_matches_the_swift_form() {
    assert_eq!(super::conversation_date(1_744_050_000_000), "2025-04-07T18:20:00.000Z");
    assert_eq!(super::conversation_date(1_744_050_000_123), "2025-04-07T18:20:00.123Z");
    assert_eq!(super::conversation_date(1_800_000_000_000), "2027-01-15T08:00:00.000Z");
}

/// K-331: the conversation date is proleptic Gregorian (1582-10-14 exists;
/// the Julian-to-Gregorian switch is not applied) and is clamped to the
/// codec's 0001-01-01T00:00:00.000Z .. 9999-12-31T23:59:59.999Z range.
/// Swift twin: `FactQualificationConversationDateTests.conversationDateIsProlepticGregorianAndClamped` (R-14).
#[test]
fn conversation_date_is_proleptic_gregorian_and_clamped() {
    for (ms, expected) in [
        // Last millisecond before the 1582-10-15 Gregorian start.
        (-12_219_292_801_000_i64, "1582-10-14T23:59:59.000Z"),
        // The floor of the range.
        (-62_135_596_800_000, "0001-01-01T00:00:00.000Z"),
        // The last millisecond of the range.
        (253_402_300_799_999, "9999-12-31T23:59:59.999Z"),
        // One millisecond past the ceiling is clamped to it.
        (253_402_300_800_000, "9999-12-31T23:59:59.999Z"),
        // One millisecond below the floor is clamped to it.
        (-62_135_596_800_001, "0001-01-01T00:00:00.000Z"),
    ] {
        assert_eq!(super::conversation_date(ms), expected, "epoch ms {ms}");
    }
}
