import Foundation
import Testing
@testable import MootManager

@Suite struct TunnelReviewOutcomePayloadTests {
    @Test(arguments: ["accept", "reject"])
    func encodesTheRequestIdAndDecision(decision: String) throws {
        let request = try #require(LaneReviewRequest(body: Data(#"{"id":"ABCDEF12-1234-5678-9ABC-DEF012345678","decision":"\#(decision)"}"#.utf8), decisions: ["accept", "reject"]))
        let encoded = try JSONSerialization.jsonObject(with: JSONEncoder().encode(TunnelReviewOutcomePayload(request: request))) as? NSDictionary
        #expect(encoded == ["tunnelId": "abcdef12-1234-5678-9abc-def012345678", "decision": decision] as NSDictionary)
    }
}
