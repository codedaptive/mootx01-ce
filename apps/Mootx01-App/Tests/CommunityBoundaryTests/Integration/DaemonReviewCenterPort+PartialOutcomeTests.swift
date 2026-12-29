import AriaMCPWire
import ServingLib
import Foundation
import MootCommunityGateway
@testable import MootCommunityUI
import Testing

// Tests of DaemonReviewCenterPort.partialOutcome(_:), called directly.

@Suite("DaemonReviewCenterPort partial outcome")
struct DaemonReviewCenterPortPartialOutcomeTests {
    @Test("a well-formed partial payload decodes its kept ids and skipped count")
    func partialOutcomeDecodes() {
        #expect(DaemonReviewCenterPort.partialOutcome([
            "keptMemoryIDs": .array([.string("k1")]), "skippedCount": .integer(1),
        ]) == .partiallyApplied(keptMemoryIDs: ["k1"], skippedCount: 1))
        #expect(DaemonReviewCenterPort.partialOutcome([
            "keptMemoryIDs": .array([]), "skippedCount": .integer(2),
        ]) == .partiallyApplied(keptMemoryIDs: [], skippedCount: 2))
    }

    @Test("a partial payload with a missing or negative count, no kept array, or a non-string or empty id is nil")
    func partialOutcomeRejectsMalformed() {
        let payloads: [[String: JSONValue]] = [
            ["keptMemoryIDs": .array([.string("k1")])],
            ["keptMemoryIDs": .array([]), "skippedCount": .integer(-1)],
            ["skippedCount": .integer(1)],
            ["keptMemoryIDs": .array([.integer(7)]), "skippedCount": .integer(1)],
            ["keptMemoryIDs": .array([.string("k1"), .string("")]), "skippedCount": .integer(1)],
            ["keptMemoryIDs": .array([.string("")]), "skippedCount": .integer(1)],
        ]
        for payload in payloads {
            #expect(DaemonReviewCenterPort.partialOutcome(payload) == nil)
        }
    }
}
