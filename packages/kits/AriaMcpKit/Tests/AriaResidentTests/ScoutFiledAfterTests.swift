import Foundation
import Testing
@testable import AriaResident
import GeniusLocusKit

@Suite("Scout filed-after")
struct ScoutFiledAfterTests {
    static let cases: [(now: Date, previousFire: Date?, expected: Date)] = [
        (Date(timeIntervalSince1970: 1_700_000_000), nil, Date(timeIntervalSince1970: 1_699_913_600)),
        (Date(timeIntervalSince1970: 1_700_000_000), Date(timeIntervalSince1970: 1_699_990_000), Date(timeIntervalSince1970: 1_699_990_000)),
    ]

    @Test(arguments: cases)
    func scoutFiledAfterResult(row: (now: Date, previousFire: Date?, expected: Date)) {
        #expect(scoutFiledAfter(
            now: row.now,
            previousFire: row.previousFire,
            lookback: ContradictionScoutSignal.huntLookbackSeconds
        ) == row.expected)
    }
}
