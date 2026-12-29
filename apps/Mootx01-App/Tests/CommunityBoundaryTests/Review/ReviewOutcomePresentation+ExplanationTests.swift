import Testing
@testable import MootCommunityUI

// Tests of ReviewOutcomePresentation.explanation(for:), the line under the primary
// outcome sentence. The test host's Bundle.main has no Community strings table, so
// dotted keys resolve to themselves here.

@Suite("Review outcome explanation")
struct ReviewOutcomePresentationExplanationTests {

    @Test("recognized action reasons use the Community explanation")
    func recognizedReasonExplanation() throws {
        let outcomes: [ReviewActionOutcome] = [
            .refused("action-refused"), .conflict("action-refused"), .failed("action-refused"),
        ]
        for outcome in outcomes {
            let explanation = try #require(ReviewOutcomePresentation.explanation(for: outcome))
            #expect(explanation == CommunityDaemonReason(code: "action-refused").explanation)
            #expect(!explanation.contains("action-refused"))
        }
    }

    @Test("unknown action reasons have no extra explanation")
    func unknownReasonHasNoExplanation() {
        let outcomes: [ReviewActionOutcome] = [
            .refused("unknown-reason"), .conflict("unknown-reason"), .failed("unknown-reason"),
        ]
        for outcome in outcomes {
            #expect(ReviewOutcomePresentation.explanation(for: outcome) == nil)
        }
    }

    // The unit bundle has no Community table, so the key is pinned here and the English
    // one/other forms are pinned by CommunityLocalizationTableTests.
    @Test("partial outcome explains positive skipped counts without a detail line")
    func partialSkippedExplanation() throws {
        let outcome = ReviewActionOutcome.partiallyApplied(keptMemoryIDs: [], skippedCount: 2)
        let explanation = try #require(ReviewOutcomePresentation.explanation(for: outcome))
        #expect(explanation == "review.outcome.partially.skipped 2")
        #expect(ReviewOutcomePresentation.detail(for: outcome) == nil)
    }

    @Test("successful and stale outcomes and a zero partial count have no explanation")
    func reasonFreeOutcomesHaveNoExplanation() {
        let outcomes: [ReviewActionOutcome] = [
            .applied, .alreadyApplied, .staleSession,
            .partiallyApplied(keptMemoryIDs: [], skippedCount: 0),
        ]
        for outcome in outcomes {
            #expect(ReviewOutcomePresentation.explanation(for: outcome) == nil)
        }
    }
}
