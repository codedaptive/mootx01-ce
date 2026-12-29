import Foundation
import Testing
@testable import MootManager

@Suite struct ReviewActionArgumentsTests {
    @Test func encodesExactKeys() throws {
        let actual = try #require(JSONSerialization.jsonObject(with: JSONEncoder().encode(ReviewActionArguments(actionID: "a", sessionID: "s"))) as? NSDictionary)
        #expect(actual == ["actionID":"a", "sessionID":"s"] as NSDictionary)
    }
}
