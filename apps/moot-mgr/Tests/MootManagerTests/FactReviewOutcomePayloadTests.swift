import Foundation
import Testing
@testable import MootManager

@Suite struct FactReviewOutcomePayloadTests {
    private let id = "abcdef12-1234-5678-9abc-def012345678"

    private func request(_ decision: String) throws -> LaneReviewRequest {
        try #require(LaneReviewRequest(body: Data(#"{"id":"ABCDEF12-1234-5678-9ABC-DEF012345678","decision":"\#(decision)"}"#.utf8), decisions: ["accept", "decline"]))
    }

    private func encoded(_ payload: FactReviewOutcomePayload) throws -> [String: String] {
        try #require(JSONSerialization.jsonObject(with: JSONEncoder().encode(payload)) as? [String: String])
    }

    @Test(arguments: ["accept", "decline"])
    func encodesTheRequestIdAndDecision(decision: String) throws {
        let payload = FactReviewOutcomePayload(request: try request(decision))
        #expect(try encoded(payload) == ["factId": id, "decision": decision])
    }
}
