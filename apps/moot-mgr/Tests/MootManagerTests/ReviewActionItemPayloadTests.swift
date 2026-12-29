import Foundation
import Testing
@testable import MootManager

@Suite struct ReviewActionItemPayloadTests {
    @Test func decodesAndWritesExactShape() throws {
        let value = try JSONDecoder().decode(ReviewActionItemPayload.self, from: Data(#"{"id":"a","expectedEffect":"Keep","isReversible":true,"reversalAvailable":false,"extra":1}"#.utf8))
        let actual = try #require(JSONSerialization.jsonObject(with: JSONEncoder().encode(value)) as? NSDictionary)
        #expect(actual == ["id":"a", "expectedEffect":"Keep", "isReversible":true, "reversalAvailable":false] as NSDictionary)
    }
    @Test(arguments: ["{}", #"{"id":"a","expectedEffect":"Keep","isReversible":true}"#, #"{"id":"a","expectedEffect":"Keep","isReversible":"true","reversalAvailable":false}"#])
    func rejectsInvalid(_ input: String) {
        #expect((try? JSONDecoder().decode(ReviewActionItemPayload.self, from: Data(input.utf8))) == nil)
    }
}
