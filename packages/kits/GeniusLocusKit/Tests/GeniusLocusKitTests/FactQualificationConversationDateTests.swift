import Foundation
import PersistenceKit
import Testing
@testable import GeniusLocusKit

/// The `conversation_date` handed to a self-selecting extractor is the same string in
/// both ports for the same drawer. Rust twin:
/// `fact_qualification_workflow::conversation_date_tests::conversation_date_matches_the_swift_form`.
@Suite struct FactQualificationConversationDateTests {
    @Test func sameInstantSameString() {
        #expect(FactQualificationWorkflow.conversationDate(Date(timeIntervalSince1970: 1_744_050_000)) == "2025-04-07T18:20:00.000Z")
        #expect(FactQualificationWorkflow.conversationDate(Date(timeIntervalSince1970: Double(1_744_050_000_123) / 1000)) == "2025-04-07T18:20:00.123Z")
        #expect(FactQualificationWorkflow.conversationDate(Date(timeIntervalSince1970: 1_800_000_000)) == "2027-01-15T08:00:00.000Z")
    }

    /// K-331: `conversationDate` prints the proleptic Gregorian calendar for
    /// 0001-9999 and clamps to that readable range, as the PersistenceKit
    /// writer does (`ISO8601.string(from:)`, PERSISTENCEKIT_SPEC I-3). Each
    /// `Date` is built exactly from integer epoch milliseconds by
    /// `ISO8601.date(epochMilliseconds:)`, which does not clamp, so the two
    /// clamp rows exercise the clamp in the formatter. Rust twin:
    /// `fact_qualification_workflow::conversation_date_tests::conversation_date_is_proleptic_gregorian_and_clamped`.
    @Test func conversationDateIsProlepticGregorianAndClamped() {
        func text(_ epochMilliseconds: Int64) -> String {
            FactQualificationWorkflow.conversationDate(ISO8601.date(epochMilliseconds: epochMilliseconds))
        }
        // The day before the Gregorian reform. Proleptic Gregorian has 1582-10-14;
        // the Foundation formatter's hybrid calendar prints 1582-10-04 (Julian).
        #expect(text(-12_219_292_801_000) == "1582-10-14T23:59:59.000Z")
        // The floor of the calendar: 0001-01-01T00:00:00.000Z, exact.
        #expect(text(-62_135_596_800_000) == "0001-01-01T00:00:00.000Z")
        // The ceiling: the last millisecond of 9999, exact.
        #expect(text(253_402_300_799_999) == "9999-12-31T23:59:59.999Z")
        // One millisecond past the ceiling clamps to the ceiling, not 10000-01-01.
        #expect(text(253_402_300_800_000) == "9999-12-31T23:59:59.999Z")
        // One millisecond before the floor clamps to the floor, not a year 0 or negative year.
        #expect(text(-62_135_596_800_001) == "0001-01-01T00:00:00.000Z")
    }
}
