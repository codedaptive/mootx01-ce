import Foundation
import Testing
@testable import MootManager

@Suite struct ReviewReceiptPayloadTests {
    @Test func decodesAndWritesExactShape() throws {
        let value = try JSONDecoder().decode(ReviewReceiptPayload.self, from: Data(#"{"sessionID":"abcdef12-1234-5678-9abc-def012345678","completedAt":"2026-01-02T03:04:05Z","summary":"Done","extra":"drop"}"#.utf8))
        let actual = try #require(JSONSerialization.jsonObject(with: JSONEncoder().encode(value)) as? NSDictionary)
        #expect(actual == ["sessionId":"abcdef12-1234-5678-9abc-def012345678", "completedAt":"2026-01-02T03:04:05Z", "summary":"Done"] as NSDictionary)
    }
    @Test(arguments: ["{}", #"{"sessionID":7,"completedAt":"now","summary":"Done"}"#, #"{"sessionID":"s","completedAt":"now"}"#])
    func rejectsInvalid(_ input: String) {
        #expect((try? JSONDecoder().decode(ReviewReceiptPayload.self, from: Data(input.utf8))) == nil)
    }
}
