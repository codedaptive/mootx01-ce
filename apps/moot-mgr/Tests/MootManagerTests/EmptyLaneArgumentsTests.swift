import Foundation
import Testing
@testable import MootManager

@Suite struct EmptyLaneArgumentsTests {
    @Test func exactShape() throws {
        let object = try #require(JSONSerialization.jsonObject(with: JSONEncoder().encode(EmptyLaneArguments())) as? [String: String])
        #expect(object == [:])
    }
}
