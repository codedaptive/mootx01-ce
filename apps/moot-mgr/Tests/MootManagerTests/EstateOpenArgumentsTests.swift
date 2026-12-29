import Foundation
import Testing
@testable import MootManager

@Suite struct EstateOpenArgumentsTests {
    @Test func exactShape() throws {
        let value = EstateOpenArguments(estateID: "estate")
        let object = try #require(JSONSerialization.jsonObject(with: JSONEncoder().encode(value)) as? [String: String])
        #expect(object == ["estateID": "estate"])
    }
}
