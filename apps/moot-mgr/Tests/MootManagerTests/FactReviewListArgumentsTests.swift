import Foundation
import Testing
@testable import MootManager

@Suite struct FactReviewListArgumentsTests {
    @Test func exactShape() throws {
        let object = try #require(JSONSerialization.jsonObject(with: JSONEncoder().encode(FactReviewListArguments())) as? NSDictionary)
        #expect(object == ["filter": "provisional", "limit": 500] as NSDictionary)
    }
}
