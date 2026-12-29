import Foundation
import Testing
@testable import MootManager

@Suite struct RecallArgumentsTests {
    @Test func exactShape() throws {
        let object = try #require(JSONSerialization.jsonObject(with: JSONEncoder().encode(RecallArguments(query: "needle"))) as? [String: String])
        #expect(object == ["query": "needle"])
    }
}
