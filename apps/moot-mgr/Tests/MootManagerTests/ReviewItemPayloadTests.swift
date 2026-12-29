import Foundation
import Testing
@testable import MootManager

@Suite struct ReviewItemPayloadTests {
    @Test func decodesAndWritesExactShape() throws {
        let value = try JSONDecoder().decode(ReviewItemPayload.self, from: Data(#"{"id":"i","subject":"Subject","detail":"Detail","extra":1}"#.utf8))
        let actual = try #require(JSONSerialization.jsonObject(with: JSONEncoder().encode(value)) as? NSDictionary)
        #expect(actual == ["id":"i", "subject":"Subject", "detail":"Detail"] as NSDictionary)
    }
    @Test(arguments: ["{}", #"{"id":"i","subject":"Subject"}"#, #"{"id":"i","subject":"Subject","detail":7}"#])
    func rejectsInvalid(_ input: String) {
        #expect((try? JSONDecoder().decode(ReviewItemPayload.self, from: Data(input.utf8))) == nil)
    }
}
