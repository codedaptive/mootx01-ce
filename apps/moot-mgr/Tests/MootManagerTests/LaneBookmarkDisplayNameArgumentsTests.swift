// Tests LaneBookmarkDisplayNameArguments(bookmark: String, displayName: String) and its Encodable JSON keys.
import Foundation
import Testing
@testable import MootManager

@Suite struct LaneBookmarkDisplayNameArgumentsTests {
    @Test func exactEncodedShape() throws {
        let value = LaneBookmarkDisplayNameArguments(bookmark: "AAEC/w==", displayName: "Vault")
        let actual = try #require(JSONSerialization.jsonObject(with: JSONEncoder().encode(value)) as? NSDictionary)
        let expected = try #require(JSONSerialization.jsonObject(with: Data(#"{"bookmark":"AAEC/w==","displayName":"Vault"}"#.utf8)) as? NSDictionary)
        #expect(actual == expected)
    }
}
