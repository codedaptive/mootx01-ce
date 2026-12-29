import Foundation
import Testing
@testable import MootManager

@Suite struct FactReviewArgumentsTests {
    @Test func exactShape() throws {
        let object = try #require(JSONSerialization.jsonObject(with: JSONEncoder().encode(FactReviewArguments(factID: "id", decision: "accept"))) as? [String: String])
        #expect(object == ["fact_id": "id", "decision": "accept"])
    }
}
