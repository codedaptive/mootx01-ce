import Foundation
import Mootx01TestSupport
import Testing

@Suite
struct CommunityContractReviewAdditionsTests {
    private func contract() throws -> [String: Any] {
        let root: URL
        if let path = ProcessInfo.processInfo.environment["MOOT_CONTRACT_ROOT"] {
            root = URL(fileURLWithPath: path)
        } else {
            root = URL(fileURLWithPath: #filePath)
                .deletingLastPathComponent()
                .deletingLastPathComponent()
                .deletingLastPathComponent()
                .deletingLastPathComponent()
                .appendingPathComponent("Contracts/community-1.1")
        }
        let data = try Data(contentsOf: root.appendingPathComponent("contract.json"))
        return try #require(JSONSerialization.jsonObject(with: data) as? [String: Any])
    }

    private func validate(_ result: [String: Any], method: String) throws {
        let document = try contract()
        let endpoints = try #require(document["endpoints"] as? [[String: Any]])
        let endpoint = try #require(endpoints.first { $0["name"] as? String == method })
        let shape = try #require(endpoint["result"] as? String)
        try ShapeValidator(contract: document, digest: "").validate(result, shape: shape, path: "result")
    }

    private var session: [String: Any] {
        ["id": "40000000-0000-0000-0000-000000000001",
         "kind": "morning", "generatedAt": "2026-01-01T00:00:00Z",
         "sourceEstateState": "estate-state", "sections": [], "actions": [],
         "duplicateGroups": [], "completionStatus": ["state": "inProgress"]]
    }

    @Test func sessionAcceptsSkippedCountAtOutcomeLevel() throws {
        #expect(throws: Never.self) {
            try validate(["outcome": "session", "session": session, "skippedCount": 2],
                         method: "moot_community_review_session")
        }
    }

    @Test func sessionRequiresSkippedCount() throws {
        #expect(throws: (any Error).self) {
            try validate(["outcome": "session", "session": session],
                         method: "moot_community_review_session")
        }
    }

    @Test func partialResolutionAcceptsKeptMemoryIDs() throws {
        #expect(throws: Never.self) {
            try validate(["outcome": "partiallyApplied",
                          "keptMemoryIDs": ["40000000-0000-0000-0000-000000000009"],
                          "skippedCount": 1], method: "moot_community_review_resolve_duplicate")
        }
    }

    @Test func partialResolutionAcceptsEmptyKeptMemoryIDs() throws {
        #expect(throws: Never.self) {
            try validate(["outcome": "partiallyApplied", "keptMemoryIDs": [], "skippedCount": 1],
                         method: "moot_community_review_resolve_duplicate")
        }
    }

    @Test func refusalAcceptsEverAccepted() throws {
        #expect(throws: Never.self) {
            try validate(["outcome": "refused", "reason": "ever-accepted"],
                         method: "moot_community_review_resolve_duplicate")
        }
    }

    @Test func refusalAcceptsAboveUnlock() throws {
        #expect(throws: Never.self) {
            try validate(["outcome": "refused", "reason": "above-unlock"],
                         method: "moot_community_review_resolve_duplicate")
        }
    }

}
