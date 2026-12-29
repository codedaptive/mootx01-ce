import Foundation
import Testing
@testable import MootManager

@Suite struct TunnelReviewArgumentsTests {
    @Test func exactShape() throws {
        let object = try #require(JSONSerialization.jsonObject(with: JSONEncoder().encode(TunnelReviewArguments(tunnelID: "id", decision: "reject"))) as? [String: String])
        #expect(object == ["tunnel_id": "id", "decision": "reject"])
    }
}
