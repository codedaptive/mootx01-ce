import Foundation
import Testing
@testable import MootManager

@Suite struct ReviewSectionPayloadTests {
    @Test func decodesAndWritesExactShape() throws {
        let value = try JSONDecoder().decode(ReviewSectionPayload.self, from: Data(#"{"id":"s","title":"Today","items":[{"id":"i","subject":"Subject","detail":"Detail","extra":1}],"extra":1}"#.utf8))
        let actual = try #require(JSONSerialization.jsonObject(with: JSONEncoder().encode(value)) as? NSDictionary)
        #expect(actual == ["id":"s", "title":"Today", "items":[["id":"i", "subject":"Subject", "detail":"Detail"]]] as NSDictionary)
    }
    @Test(arguments: ["{}", #"{"id":"s","title":"Today"}"#, #"{"id":"s","title":"Today","items":7}"#, #"{"id":"s","title":"Today","items":[{}]}"#])
    func rejectsInvalid(_ input: String) {
        #expect((try? JSONDecoder().decode(ReviewSectionPayload.self, from: Data(input.utf8))) == nil)
    }
}
