import AriaMCPWire
import ServingLib
import Foundation
import MootCommunityGateway
@testable import MootCommunityUI
import Testing

// Drives DaemonReviewCenterPort's session load and duplicate resolution over
// FeatureCallerFixture and checks the skipped count and refusal they carry.

@Suite("Community review adapter session wire")
struct DaemonReviewCenterPortSessionWireTests {
    @Test("review retains the sibling session skipped count", arguments: [0, 2])
    func reviewSessionSkippedCount(count: Int) async throws {
        let reply: JSONValue = .object([
            "outcome": .string("session"),
            "skippedCount": .integer(Int64(count)),
            "session": .object([
                "id": .string("11111111-1111-4111-8111-111111111111"),
                "kind": .string("morning"),
                "generatedAt": .string("2026-08-21T14:30:00Z"),
                "sourceEstateState": .string("estate-state-1"),
                "sections": .array([]), "actions": .array([]), "duplicateGroups": .array([]),
                "completionStatus": .object(["state": .string("inProgress")]),
            ]),
        ])
        let box = CommunityFeatureCallerBox()
        await box.attach(FeatureCallerFixture(responses: ["moot_community_review_session": reply]))
        let result = await DaemonReviewCenterPort(callerBox: box).loadSession(kind: .morning)
        guard case .session(let session) = result else {
            Issue.record("Expected session, got \(result)")
            return
        }
        #expect(session.skippedCount == count)
    }

    @Test("review preserves an ever-accepted refusal")
    func reviewEverAcceptedRefusalWire() async {
        let box = CommunityFeatureCallerBox()
        await box.attach(FeatureCallerFixture(responses: [
            "moot_community_review_resolve_duplicate": .object([
                "outcome": .string("refused"), "reason": .string("ever-accepted"),
            ]),
        ]))
        let result = await DaemonReviewCenterPort(callerBox: box).resolveGroup(
            Fakes.group1ID, choiceID: Fakes.choice1ID, in: Fakes.session1ID
        )
        #expect(result == .refused("ever-accepted"))
    }

    @Test("review rejects missing, non-integer, or negative session skipped counts")
    func reviewMalformedSessionSkippedCount() async {
        let session: JSONValue = .object([
            "id": .string("11111111-1111-4111-8111-111111111111"),
            "kind": .string("morning"),
            "generatedAt": .string("2026-08-21T14:30:00Z"),
            "sourceEstateState": .string("estate-state-1"),
            "sections": .array([]),
            "actions": .array([]),
            "duplicateGroups": .array([]),
            "completionStatus": .object(["state": .string("inProgress")]),
        ])
        let replies: [JSONValue] = [
            .object(["outcome": .string("session"), "session": session]),
            .object(["outcome": .string("session"), "session": session, "skippedCount": .string("2")]),
            .object(["outcome": .string("session"), "session": session, "skippedCount": .integer(-1)]),
        ]
        for reply in replies {
            let box = CommunityFeatureCallerBox()
            await box.attach(FeatureCallerFixture(responses: ["moot_community_review_session": reply]))
            let result = await DaemonReviewCenterPort(callerBox: box).loadSession(kind: .morning)
            #expect(result == .blocked(reason: "malformed-daemon-response"))
        }
    }
}
