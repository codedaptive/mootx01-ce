import Foundation
@testable import MootCommunityUI
import Testing

// Census items R-C14 and R-C15 (apps/Mootx01-App/docs/UI_ACCEPTANCE_CENSUS.md):
// the review presentation provides human explanations and labeled technical
// details, and keeps raw reason codes out of the VoiceOver label.

@Suite("Review blocked-state presentation (R-C14, R-C15)")
struct ReviewBlockedPresentationTests {
    static let sessionID = UUID(uuid: (0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1))
    static let nonBlockedStatuses: [(ReviewModeStatus, String)] = [
        (.available, "Available"),
        (.due, "Due now"),
        (.inProgress(sessionID: sessionID), "In progress"),
        (.completed(receipt: ReviewCompletionReceipt(
            sessionID: sessionID, completedAt: Date(timeIntervalSince1970: 0), summary: "")), "Completed"),
    ]
    static let blockedCodes = ["daemon-unavailable-or-malformed", "brand-new-condition"]

    @Test("non-blocked dashboard statuses have their expected labels", arguments: nonBlockedStatuses)
    func nonBlockedStatusLabel(status: ReviewModeStatus, expected: String) {
        #expect(ReviewModeStatusPresentation.label(for: status) == expected)
    }

    @Test("blocked dashboard labels are human sentences, not reason codes", arguments: blockedCodes)
    func blockedStatusLabel(code: String) {
        let label = ReviewModeStatusPresentation.label(for: .blocked(reason: code))
        #expect(label != code)
        #expect(!label.contains(code))
        #expect(label.contains(" "))
    }

    @Test("non-blocked dashboard statuses have no blocked detail", arguments: nonBlockedStatuses)
    func nonBlockedStatusHasNoDetail(status: ReviewModeStatus, expected: String) {
        #expect(ReviewModeStatusPresentation.blockedDetail(for: status) == nil)
    }

    @Test("blocked dashboard detail labels the exact reason code", arguments: blockedCodes)
    func blockedStatusDetail(code: String) throws {
        let detail = try #require(ReviewModeStatusPresentation.blockedDetail(for: .blocked(reason: code)))
        #expect(detail.contains(code))
        #expect(detail != code)
    }

    @Test("session blocked explanation is a human sentence without the code", arguments: blockedCodes)
    func sessionExplanation(code: String) {
        let explanation = ReviewSessionBlockedPresentation(reason: code).explanation
        #expect(explanation.contains(" "))
        #expect(!explanation.contains(code))
    }

    @Test("session blocked technical detail labels the exact code", arguments: blockedCodes)
    func sessionTechnicalDetail(code: String) {
        let detail = ReviewSessionBlockedPresentation(reason: code).technicalDetail
        #expect(detail.contains(code))
        #expect(detail != code)
    }

    @Test("session VoiceOver label includes the explanation, not the code", arguments: blockedCodes)
    func sessionAccessibilityLabel(code: String) {
        let presentation = ReviewSessionBlockedPresentation(reason: code)
        #expect(!presentation.accessibilityLabel.contains(code))
        #expect(presentation.accessibilityLabel.contains(presentation.explanation))
    }
}
