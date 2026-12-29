import AriaMCPWire
import Foundation
import MootCommunityGateway
@testable import MootCommunityUI
import Testing

// Reads the frozen review fixture from apps/mootx01/Contracts/community-1.1 on disk,
// so this test is integration.
@Suite("Community production feature adapters")
struct DaemonCommunityFeaturePortTests {
    @Test("review adapter preserves the duplicate explanation from the frozen fixture")
    func reviewDuplicateExplanationMatchesFrozenFixture() async throws {
        let response = try frozenFixtureResult(
            family: "review",
            caseID: "review-session-ordered-with-duplicate"
        )
        let caller = FeatureCallerFixture(responses: [
            "moot_community_review_session": response,
        ])
        let box = CommunityFeatureCallerBox()
        await box.attach(caller)

        let result = await DaemonReviewCenterPort(callerBox: box).loadSession(kind: .morning)
        let session: ReviewSession
        switch result {
        case .session(let decoded):
            session = decoded
        case .blocked(let reason):
            Issue.record("frozen fixture was blocked: \(reason)")
            return
        }

        #expect(session.duplicateGroups.first?.reason ==
            "Both records have the same canonical source fingerprint.")
    }
}
