import Foundation
import Testing
@testable import MootManager

@Suite struct ReviewModePayloadTests {
    @Test(arguments: [
        (#"{"kind":"morning","status":"available","extra":1}"#, #"{"kind":"morning","status":"available"}"#),
        (#"{"kind":"weekly","status":"due"}"#, #"{"kind":"weekly","status":"due"}"#),
        (#"{"kind":"endOfDay","status":"inProgress","sessionID":"s"}"#, #"{"kind":"endOfDay","status":"inProgress","sessionId":"s"}"#),
        (#"{"kind":"morning","status":"completed","receipt":{"sessionID":"s","completedAt":"now","summary":"Done"}}"#, #"{"kind":"morning","status":"completed","receipt":{"sessionId":"s","completedAt":"now","summary":"Done"}}"#),
        (#"{"kind":"weekly","status":"blocked","reason":"Secret drawer text"}"#, #"{"kind":"weekly","status":"blocked","reason":"unknown"}"#)
    ])
    func decodesAndWritesVariant(input: String, expected: String) throws {
        let value = try JSONDecoder().decode(ReviewModePayload.self, from: Data(input.utf8))
        let actual = try #require(JSONSerialization.jsonObject(with: JSONEncoder().encode(value)) as? NSDictionary)
        let wanted = try #require(JSONSerialization.jsonObject(with: Data(expected.utf8)) as? NSDictionary)
        #expect(actual == wanted)
    }
    @Test(arguments: ["{}", #"{"kind":"other","status":"available"}"#, #"{"kind":"morning","status":"other"}"#, #"{"kind":"morning","status":"inProgress"}"#, #"{"kind":"morning","status":"completed"}"#, #"{"kind":"morning","status":"blocked"}"#, #"{"kind":"morning","status":"blocked","reason":7}"#])
    func rejectsInvalid(_ input: String) {
        #expect((try? JSONDecoder().decode(ReviewModePayload.self, from: Data(input.utf8))) == nil)
    }
}
