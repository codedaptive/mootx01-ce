import Foundation
import Testing
@testable import MootManager

@Suite struct ReviewKindArgumentsTests {
    @Test func encodesExactKeys() throws {
        let actual = try #require(JSONSerialization.jsonObject(with: JSONEncoder().encode(ReviewKindArguments(kind: "morning"))) as? NSDictionary)
        #expect(actual == ["kind":"morning"] as NSDictionary)
    }
}
