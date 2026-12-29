import Foundation
import Testing
@testable import MootManager

@Suite struct ReviewActionOutcomePayloadTests {
    @Test(arguments: [
        (#"{}"#, #"{"action":"apply","sessionId":"session","actionId":"action"}"#),
        (#"{"outcome":"applied","sessionID":"forged","actionID":"forged"}"#, #"{"action":"apply","sessionId":"session","actionId":"action","outcome":"applied"}"#),
        (#"{"outcome":"alreadyApplied"}"#, #"{"action":"apply","sessionId":"session","actionId":"action","outcome":"alreadyApplied"}"#),
        (#"{"outcome":"staleSession"}"#, #"{"action":"apply","sessionId":"session","actionId":"action","outcome":"staleSession"}"#),
        (#"{"outcome":"partiallyApplied","keptMemoryIDs":["abcdef12-1234-5678-9abc-def012345678"],"skippedCount":3}"#, #"{"action":"apply","sessionId":"session","actionId":"action","outcome":"partiallyApplied","keptMemoryIds":["abcdef12-1234-5678-9abc-def012345678"],"skippedCount":3}"#),
        (#"{"outcome":"conflict","reason":"action-conflict"}"#, #"{"action":"apply","sessionId":"session","actionId":"action","outcome":"conflict","reason":"action-conflict"}"#),
        (#"{"outcome":"refused","reason":"Secret drawer text"}"#, #"{"action":"apply","sessionId":"session","actionId":"action","outcome":"refused","reason":"unknown"}"#),
        (#"{"outcome":"failed","reason":"unexpected-failure"}"#, #"{"action":"apply","sessionId":"session","actionId":"action","outcome":"failed","reason":"unexpected-failure"}"#)
    ])
    func writesRequestIdentityAndDecodedOutcome(input: String, expected: String) throws {
        let value = try #require(ReviewActionOutcomePayload(action: "apply", sessionId: "session", actionId: "action", groupId: nil, choiceId: nil, state: Data(input.utf8)))
        let actual = try #require(JSONSerialization.jsonObject(with: JSONEncoder().encode(value)) as? NSDictionary)
        let wanted = try #require(JSONSerialization.jsonObject(with: Data(expected.utf8)) as? NSDictionary)
        #expect(actual == wanted)
    }
    @Test(arguments: [#"{"outcome":"other"}"#, #"{"outcome":"conflict"}"#, #"{"outcome":"refused","reason":7}"#, #"{"outcome":"partiallyApplied","keptMemoryIDs":[]}"#, #"{"outcome":"partiallyApplied","skippedCount":1}"#, #"{"outcome":"partiallyApplied","keptMemoryIDs":[],"skippedCount":-1}"#, #"{"outcome":"partiallyApplied","keptMemoryIDs":[],"skippedCount":"3"}"#])
    func rejectsMalformedOutcome(_ input: String) {
        #expect(ReviewActionOutcomePayload(action: "apply", sessionId: "session", actionId: "action", groupId: nil, choiceId: nil, state: Data(input.utf8)) == nil)
    }
}
