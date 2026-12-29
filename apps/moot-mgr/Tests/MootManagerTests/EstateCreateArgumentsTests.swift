import Foundation
import Testing
@testable import MootManager

@Suite struct EstateCreateArgumentsTests {
    @Test func exactShape() throws {
        let value = EstateCreateArguments(name: "Home")
        let object = try #require(JSONSerialization.jsonObject(with: JSONEncoder().encode(value)) as? [String: String])
        #expect(object == ["name": "Home"])
    }
}
