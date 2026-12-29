import Foundation
import Testing
@testable import MootManager

@Suite struct ReviewCompleteOutcomePayloadTests {
    @Test(arguments: [
        (#"{}"#, #"{"action":"complete","sessionId":"s"}"#),
        (#"{"outcome":"completed","receipt":{"sessionID":"s","completedAt":"2026-01-01T00:00:00Z","summary":"Done"}}"#, #"{"action":"complete","sessionId":"s","outcome":"completed","receipt":{"sessionId":"s","completedAt":"2026-01-01T00:00:00Z","summary":"Done"}}"#),
        (#"{"outcome":"refused","reason":"Secret drawer text"}"#, #"{"action":"complete","sessionId":"s","outcome":"refused","reason":"unknown"}"#),
        (#"{"outcome":"failed","reason":"unexpected-failure"}"#, #"{"action":"complete","sessionId":"s","outcome":"failed","reason":"unexpected-failure"}"#)
    ])
    func writesOutcome(input: String, expected: String) throws {
        let value = try #require(ReviewCompleteOutcomePayload(sessionId: "s", state: Data(input.utf8)))
        let actual = try #require(JSONSerialization.jsonObject(with: JSONEncoder().encode(value)) as? NSDictionary)
        let wanted = try #require(JSONSerialization.jsonObject(with: Data(expected.utf8)) as? NSDictionary)
        #expect(actual == wanted)
    }
    @Test(arguments: [#"{"outcome":"other"}"#, #"{"outcome":"completed"}"#, #"{"outcome":"refused"}"#, #"{"outcome":"failed","reason":7}"#])
    func rejectsMalformedOutcome(_ input: String) {
        #expect(ReviewCompleteOutcomePayload(sessionId: "s", state: Data(input.utf8)) == nil)
    }
}
