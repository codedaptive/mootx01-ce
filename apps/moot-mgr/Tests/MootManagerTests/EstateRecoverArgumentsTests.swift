import Foundation
import Testing
@testable import MootManager

@Suite struct EstateRecoverArgumentsTests {
    @Test func exactShape() throws {
        let value = EstateRecoverArguments(choiceID: "restore-last-good")
        let object = try #require(JSONSerialization.jsonObject(with: JSONEncoder().encode(value)) as? [String: String])
        #expect(object == ["choiceID": "restore-last-good"])
    }
}
