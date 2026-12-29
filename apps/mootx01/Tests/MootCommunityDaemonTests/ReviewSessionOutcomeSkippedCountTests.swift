import Foundation
import Testing
@testable import AriaMCP
@testable import MootCommunityDaemon
import ServingLib

private func reviewSessionForSkippedCount() -> ReviewSession {
    ReviewSession(
        id: UUID(),
        kind: .morning,
        generatedAt: Date(timeIntervalSince1970: 0),
        sourceEstateState: "estate",
        sections: [],
        actions: [],
        duplicateGroups: [],
        completionStatus: .notStarted
    )
}

private func reviewStructuredContent(_ result: JSONValue) -> [String: JSONValue]? {
    guard case .object(let outer) = result,
          case .object(let content) = outer["structuredContent"] else { return nil }
    return content
}

@Suite struct ReviewSessionOutcomeSkippedCountTests {
    @Test func sessionEmitsSkippedCountAndOutcome() throws {
        let outcome = ReviewSessionOutcome.session(reviewSessionForSkippedCount(), skippedCount: 2)
        let content = try #require(reviewStructuredContent(outcome.toJSONValue()))
        #expect(content["skippedCount"] == .integer(2))
        #expect(content["outcome"] == .string("session"))
    }

    @Test func skippedCountIsNotNestedInSession() throws {
        let outcome = ReviewSessionOutcome.session(reviewSessionForSkippedCount(), skippedCount: 2)
        let content = try #require(reviewStructuredContent(outcome.toJSONValue()))
        guard case .object(let session) = content["session"] else {
            Issue.record("Expected a nested session object")
            return
        }
        #expect(session["skippedCount"] == nil)
    }

    @Test func zeroSkippedCountIsPresent() throws {
        let outcome = ReviewSessionOutcome.session(reviewSessionForSkippedCount(), skippedCount: 0)
        let content = try #require(reviewStructuredContent(outcome.toJSONValue()))
        #expect(content["skippedCount"] == .integer(0))
    }

    @Test func blockedOutcomeHasNoSkippedCount() throws {
        let outcome = ReviewSessionOutcome.blocked(reason: "daemon-blocked")
        let content = try #require(reviewStructuredContent(outcome.toJSONValue()))
        #expect(content["skippedCount"] == nil)
    }
}
