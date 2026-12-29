// Tests TransferPlanTokenArguments(planToken: String) and its Encodable JSON keys.
import Foundation
import Testing
@testable import MootManager

@Suite struct TransferPlanTokenArgumentsTests {
    @Test func exactEncodedShape() throws {
        let value = TransferPlanTokenArguments(planToken: "plan-T")
        let actual = try #require(JSONSerialization.jsonObject(with: JSONEncoder().encode(value)) as? NSDictionary)
        let expected = try #require(JSONSerialization.jsonObject(with: Data(#"{"planToken":"plan-T"}"#.utf8)) as? NSDictionary)
        #expect(actual == expected)
    }
}
