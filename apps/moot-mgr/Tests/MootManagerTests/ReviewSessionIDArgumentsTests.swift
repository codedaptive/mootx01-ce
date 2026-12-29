import Foundation
import Testing
@testable import MootManager

@Suite struct ReviewSessionIDArgumentsTests {
    @Test func encodesExactKeys() throws {
        let actual = try #require(JSONSerialization.jsonObject(with: JSONEncoder().encode(ReviewSessionIDArguments(sessionID: "s"))) as? NSDictionary)
        #expect(actual == ["sessionID":"s"] as NSDictionary)
    }
}
