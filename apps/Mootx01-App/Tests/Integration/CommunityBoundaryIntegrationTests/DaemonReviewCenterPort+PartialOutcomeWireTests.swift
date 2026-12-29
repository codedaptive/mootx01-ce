import AriaMCPWire
import ServingLib
import Foundation
import MootCommunityGateway
@testable import MootCommunityUI
import Testing

// Drives DaemonReviewCenterPort's resolveGroup, applyAction and reverseAction over
// FeatureCallerFixture and checks how they carry partial-outcome payloads.

@Suite("DaemonReviewCenterPort partial outcome wire")
struct DaemonReviewCenterPortPartialOutcomeWireTests {
    @Test("review retains partial action payloads for all action operations")
    func reviewPartialPayloadWire() async {
        let cases: [(JSONValue, ReviewActionOutcome)] = [
            (.object(["outcome": .string("partiallyApplied"), "keptMemoryIDs": .array([.string("k1")]), "skippedCount": .integer(1)]),
             .partiallyApplied(keptMemoryIDs: ["k1"], skippedCount: 1)),
            (.object(["outcome": .string("partiallyApplied"), "keptMemoryIDs": .array([]), "skippedCount": .integer(2)]),
             .partiallyApplied(keptMemoryIDs: [], skippedCount: 2)),
        ]
        for (reply, expected) in cases {
            let box = CommunityFeatureCallerBox()
            await box.attach(FeatureCallerFixture(responses: [
                "moot_community_review_resolve_duplicate": reply,
                "moot_community_review_apply": reply,
                "moot_community_review_reverse": reply,
            ]))
            let port = DaemonReviewCenterPort(callerBox: box)
            #expect(await port.resolveGroup(Fakes.group1ID, choiceID: Fakes.choice1ID, in: Fakes.session1ID) == expected)
            #expect(await port.applyAction(Fakes.action1ID, in: Fakes.session1ID) == expected)
            #expect(await port.reverseAction(Fakes.action1ID, in: Fakes.session1ID) == expected)
        }
    }

    @Test("review rejects malformed partial action payloads")
    func reviewMalformedPartialPayload() async {
        let replies: [JSONValue] = [
            .object(["outcome": .string("partiallyApplied"), "keptMemoryIDs": .array([.string("k1")])]),
            .object(["outcome": .string("partiallyApplied"), "keptMemoryIDs": .array([]), "skippedCount": .integer(-1)]),
            .object(["outcome": .string("partiallyApplied"), "skippedCount": .integer(1)]),
            .object(["outcome": .string("partiallyApplied"), "keptMemoryIDs": .array([.integer(3)]), "skippedCount": .integer(1)]),
            .object(["outcome": .string("partiallyApplied"), "keptMemoryIDs": .array([.string("k1"), .string("")]), "skippedCount": .integer(1)]),
            .object(["outcome": .string("partiallyApplied"), "keptMemoryIDs": .array([.string("")]), "skippedCount": .integer(1)]),
        ]
        for reply in replies {
            let box = CommunityFeatureCallerBox()
            await box.attach(FeatureCallerFixture(responses: ["moot_community_review_resolve_duplicate": reply]))
            let result = await DaemonReviewCenterPort(callerBox: box).resolveGroup(
                Fakes.group1ID, choiceID: Fakes.choice1ID, in: Fakes.session1ID
            )
            #expect(result == .failed("malformed-daemon-response"))
        }
    }
}
