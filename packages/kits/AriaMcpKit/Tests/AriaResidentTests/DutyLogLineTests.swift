// Pins the duty log line's text for each count it is given.

import Testing
@testable import AriaResident
import GeniusLocusKit

@Suite("Duty log line")
struct DutyLogLineTests {
    static let cases: [(kind: DutyKind, paid: Int, refused: Int, skipped: Int, remaining: Int, text: String)] = [
        (.subjectBackfill, 3, 2, 1, 40, "AriaResident duty subject-backfill: 3 paid, 2 refused, 1 skipped, 40 remaining"),
        (.subjectBackfill, 0, 0, 12, 12, "AriaResident duty subject-backfill: 0 paid, 0 refused, 12 skipped, 12 remaining"),
        (.spanEncode, 5, 0, 0, 0, "AriaResident duty span-encode: 5 paid, 0 refused, 0 skipped, 0 remaining"),
    ]

    @Test(arguments: cases)
    func dutyLogLineFormat(row: (kind: DutyKind, paid: Int, refused: Int, skipped: Int, remaining: Int, text: String)) {
        #expect(dutyLogLine(
            kind: row.kind, paid: row.paid, refused: row.refused, skipped: row.skipped, remaining: row.remaining
        ) == row.text)
    }
}
