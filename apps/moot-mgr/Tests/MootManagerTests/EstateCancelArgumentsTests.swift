import Foundation
import Testing
@testable import MootManager

@Suite struct EstateCancelArgumentsTests {
    @Test func exactShape() throws {
        let value = EstateCancelArguments(operationID: "operation")
        let object = try #require(JSONSerialization.jsonObject(with: JSONEncoder().encode(value)) as? [String: String])
        #expect(object == ["operationID": "operation"])
    }
}
