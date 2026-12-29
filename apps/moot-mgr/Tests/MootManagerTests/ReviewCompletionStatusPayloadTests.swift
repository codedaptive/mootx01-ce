import Foundation
import Testing
@testable import MootManager

@Suite struct ReviewCompletionStatusPayloadTests {
    @Test(arguments: [
        (#"{"state":"notStarted","extra":1}"#, #"{"state":"notStarted"}"#),
        (#"{"state":"inProgress"}"#, #"{"state":"inProgress"}"#),
        (#"{"state":"completed","receipt":{"sessionID":"s","completedAt":"now","summary":"Done"}}"#, #"{"state":"completed","receipt":{"sessionId":"s","completedAt":"now","summary":"Done"}}"#)
    ])
    func decodesAndWritesVariant(input: String, expected: String) throws {
        let value = try JSONDecoder().decode(ReviewCompletionStatusPayload.self, from: Data(input.utf8))
        let actual = try #require(JSONSerialization.jsonObject(with: JSONEncoder().encode(value)) as? NSDictionary)
        let wanted = try #require(JSONSerialization.jsonObject(with: Data(expected.utf8)) as? NSDictionary)
        #expect(actual == wanted)
    }
    @Test(arguments: ["{}", #"{"state":"unknown"}"#, #"{"state":"completed"}"#, #"{"state":"completed","receipt":7}"#])
    func rejectsInvalid(_ input: String) {
        #expect((try? JSONDecoder().decode(ReviewCompletionStatusPayload.self, from: Data(input.utf8))) == nil)
    }
}
