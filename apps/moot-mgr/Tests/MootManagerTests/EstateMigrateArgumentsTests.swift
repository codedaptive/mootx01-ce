import Foundation
import Testing
@testable import MootManager

@Suite struct EstateMigrateArgumentsTests {
    @Test func exactShape() throws {
        let value = EstateMigrateArguments(planID: "plan")
        let object = try #require(JSONSerialization.jsonObject(with: JSONEncoder().encode(value)) as? [String: String])
        #expect(object == ["planID": "plan"])
    }
}
