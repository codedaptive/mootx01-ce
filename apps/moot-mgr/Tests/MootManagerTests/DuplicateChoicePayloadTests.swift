import Foundation
import Testing
@testable import MootManager

@Suite struct DuplicateChoicePayloadTests {
    @Test func decodesAndWritesExactShape() throws {
        let value = try JSONDecoder().decode(DuplicateChoicePayload.self, from: Data(#"{"id":"c","description":"Keep","extra":1}"#.utf8))
        let actual = try #require(JSONSerialization.jsonObject(with: JSONEncoder().encode(value)) as? NSDictionary)
        #expect(actual == ["id":"c", "description":"Keep"] as NSDictionary)
    }
    @Test(arguments: ["{}", #"{"id":"c"}"#, #"{"id":"c","description":7}"#])
    func rejectsInvalid(_ input: String) {
        #expect((try? JSONDecoder().decode(DuplicateChoicePayload.self, from: Data(input.utf8))) == nil)
    }
}
