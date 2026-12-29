import Foundation
import Testing
@testable import MootManager

@Suite struct ReviewDuplicateArgumentsTests {
    @Test func encodesExactKeys() throws {
        let actual = try #require(JSONSerialization.jsonObject(with: JSONEncoder().encode(ReviewDuplicateArguments(groupID: "g", choiceID: "c", sessionID: "s"))) as? NSDictionary)
        #expect(actual == ["groupID":"g", "choiceID":"c", "sessionID":"s"] as NSDictionary)
    }
}
