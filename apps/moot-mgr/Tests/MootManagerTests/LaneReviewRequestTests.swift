import Foundation
import Testing
@testable import MootManager

@Suite struct LaneReviewRequestTests {
    @Test func canonicalizesUUID() throws {
        let request = try #require(LaneReviewRequest(body: Data(#"{"id":"ABCDEF12-1234-5678-9ABC-DEF012345678","decision":"accept"}"#.utf8), decisions: ["accept", "decline"]))
        #expect(request.id == "abcdef12-1234-5678-9abc-def012345678")
        #expect(request.decision == "accept")
    }

    @Test(arguments: ["[]", "{}", #"{"id":"no","decision":"accept"}"#, #"{"id":"abcdef12-1234-5678-9abc-def012345678","decision":"reject"}"#, #"{"id":"abcdef12-1234-5678-9abc-def012345678","decision":"accept","extra":1}"#, #"{"id":7,"decision":"accept"}"#, #"{"id":"abcdef12-1234-5678-9abc-def012345678","decision":7}"#])
    func invalidBodiesAreRejected(json: String) {
        #expect(LaneReviewRequest(body: Data(json.utf8), decisions: ["accept", "decline"]).map { _ in true } == nil)
    }
}
