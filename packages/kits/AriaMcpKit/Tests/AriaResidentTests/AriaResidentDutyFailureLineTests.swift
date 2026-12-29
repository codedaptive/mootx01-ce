import Testing
@testable import AriaResident
import GeniusLocusKit

struct AriaResidentDutyFailureLineTests {
    static let cases: [(kind: DutyKind, error: String, secret: String?, expected: String)] = [
        (
            .spanEncode,
            "Storage(\"connect postgres://moot:s3cret@db.example/estate failed\")",
            "postgres://moot:s3cret@db.example/estate",
            "AriaResident duty span-encode failed: Storage(\"connect [REDACTED] failed\")"
        ),
        (
            .anomalySweep,
            "auth failed for password s3cret",
            "postgres://moot:s3cret@db.example/estate",
            "AriaResident duty anomaly-sweep failed: auth failed for password [REDACTED]"
        ),
        (.factExtraction, "estate busy", nil, "AriaResident duty fact-extraction failed: estate busy"),
    ]

    @Test(arguments: cases)
    func dutyFailureLine(row: (kind: DutyKind, error: String, secret: String?, expected: String)) {
        #expect(AriaResident.dutyFailureLine(row.kind, error: row.error, secret: row.secret) == row.expected)
    }
}
