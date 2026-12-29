import Foundation
import Testing
@testable import FactExtractionKitProviders

@Test("a deadline rounds to the nearest millisecond and clamps instead of trapping")
func unixMillisecondsRoundsAndClamps() {
    #expect(UnixMilliseconds.from(Date(timeIntervalSince1970: 1_790_000_000.5)) == 1_790_000_000_500)
    // Shared-fixture instants (packages/libs/SubstrateTypes/Tests/Conformance/epoch_millis_rounding.json)
    // whose Date sits below the millisecond, so truncation reads one low.
    #expect(UnixMilliseconds.from(Date(timeIntervalSince1970: 1_080_089_557.541)) == 1_080_089_557_541)
    #expect(UnixMilliseconds.from(Date(timeIntervalSince1970: 98_878_436.106)) == 98_878_436_106)
    #expect(UnixMilliseconds.from(Date(timeIntervalSince1970: 1_791_194_400.0007)) == 1_791_194_400_001)
    #expect(UnixMilliseconds.from(Date(timeIntervalSince1970: .nan)) == 0)
    #expect(UnixMilliseconds.from(Date(timeIntervalSince1970: 1e17)) == .max)
    #expect(UnixMilliseconds.from(Date(timeIntervalSince1970: -1e17)) == .min)
}
