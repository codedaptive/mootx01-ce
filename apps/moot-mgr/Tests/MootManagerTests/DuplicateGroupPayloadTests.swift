import Foundation
import Testing
@testable import MootManager

@Suite struct DuplicateGroupPayloadTests {
    @Test func decodesAndWritesExactShape() throws {
        let value = try JSONDecoder().decode(DuplicateGroupPayload.self, from: Data(#"{"id":"g","reason":"Duplicate","recordIDs":["r"],"choices":[{"id":"c","description":"Keep"}],"extra":1}"#.utf8))
        let actual = try #require(JSONSerialization.jsonObject(with: JSONEncoder().encode(value)) as? NSDictionary)
        #expect(actual == ["id":"g", "reason":"Duplicate", "recordIds":["r"], "choices":[["id":"c", "description":"Keep"]]] as NSDictionary)
    }
    @Test(arguments: ["{}", #"{"id":"g","reason":"Duplicate","choices":[]}"#, #"{"id":"g","reason":"Duplicate","recordIDs":"r","choices":[]}"#, #"{"id":"g","reason":"Duplicate","recordIDs":[],"choices":[{}]}"#])
    func rejectsInvalid(_ input: String) {
        #expect((try? JSONDecoder().decode(DuplicateGroupPayload.self, from: Data(input.utf8))) == nil)
    }
}
