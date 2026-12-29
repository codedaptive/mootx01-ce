// Tests LaneBookmarkFileNameScopeArguments(bookmark: String, fileName: String, scopeToken: String) and its Encodable JSON keys.
import Foundation
import Testing
@testable import MootManager

@Suite struct LaneBookmarkFileNameScopeArgumentsTests {
    @Test func exactEncodedShape() throws {
        let value = LaneBookmarkFileNameScopeArguments(bookmark: "AAEC/w==", fileName: "backup.json", scopeToken: "eligible-all")
        let actual = try #require(JSONSerialization.jsonObject(with: JSONEncoder().encode(value)) as? NSDictionary)
        let expected = try #require(JSONSerialization.jsonObject(with: Data(#"{"bookmark":"AAEC/w==","fileName":"backup.json","scopeToken":"eligible-all"}"#.utf8)) as? NSDictionary)
        #expect(actual == expected)
    }
}
