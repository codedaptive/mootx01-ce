// Tests LaneBookmarkFileNameArguments(bookmark: String, fileName: String) and its Encodable JSON keys.
import Foundation
import Testing
@testable import MootManager

@Suite struct LaneBookmarkFileNameArgumentsTests {
    @Test func exactEncodedShape() throws {
        let value = LaneBookmarkFileNameArguments(bookmark: "AAEC/w==", fileName: "backup.json")
        let actual = try #require(JSONSerialization.jsonObject(with: JSONEncoder().encode(value)) as? NSDictionary)
        let expected = try #require(JSONSerialization.jsonObject(with: Data(#"{"bookmark":"AAEC/w==","fileName":"backup.json"}"#.utf8)) as? NSDictionary)
        #expect(actual == expected)
    }
}
