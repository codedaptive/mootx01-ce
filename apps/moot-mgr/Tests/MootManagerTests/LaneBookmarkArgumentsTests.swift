// Tests LaneBookmarkArguments(bookmark: String) and its Encodable JSON keys.
import Foundation
import Testing
@testable import MootManager

@Suite struct LaneBookmarkArgumentsTests {
    @Test func exactEncodedShape() throws {
        let value = LaneBookmarkArguments(bookmark: "AAEC/w==")
        let actual = try #require(JSONSerialization.jsonObject(with: JSONEncoder().encode(value)) as? NSDictionary)
        let expected = try #require(JSONSerialization.jsonObject(with: Data(#"{"bookmark":"AAEC/w=="}"#.utf8)) as? NSDictionary)
        #expect(actual == expected)
    }
}
