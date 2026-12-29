// Tests ObsidianStatusPayload(state: Data), a failable initializer over structuredContent.
import Foundation
import Testing
@testable import MootManager

@Suite struct ObsidianStatusPayloadTests {
    @Test(arguments: [
        (#"{"state":"starting"}"#, #"{"state":"starting"}"#),
        (#"{"state":"scanning"}"#, #"{"state":"scanning"}"#),
        (#"{"state":"synchronizing","pendingCount":2,"totalCount":5,"checkpointAt":"2026-01-02T03:04:05Z","recordCount":3}"#, #"{"state":"synchronizing","pendingCount":2,"totalCount":5,"checkpointAt":"2026-01-02T03:04:05Z","recordCount":3}"#),
        (#"{"state":"idle"}"#, #"{"state":"idle"}"#),
        (#"{"state":"waiting","until":"2026-01-02T03:04:05Z"}"#, #"{"state":"waiting","until":"2026-01-02T03:04:05Z"}"#),
        (#"{"state":"waiting","until":"not-a-date"}"#, #"{"state":"waiting"}"#),
        (#"{"state":"paused"}"#, #"{"state":"paused"}"#),
        (#"{"state":"interrupted","reason":"vault-access-revoked","retryable":true}"#, #"{"state":"interrupted","reason":"vault-access-revoked","retryable":true}"#),
        (#"{"state":"blocked","reason":"private"}"#, #"{"state":"blocked","reason":"unknown"}"#),
        (#"{"state":"failed","reason":"encode-failed","retryable":false}"#, #"{"state":"failed","reason":"unknown","retryable":false}"#)
    ])
    func variantEncodesContractShape(input: String, expected: String) throws {
        let value = try #require(ObsidianStatusPayload(state: Data(input.utf8)))
        let actual = try #require(JSONSerialization.jsonObject(with: JSONEncoder().encode(value)) as? NSDictionary)
        let wanted = try #require(JSONSerialization.jsonObject(with: Data(expected.utf8)) as? NSDictionary)
        #expect(actual == wanted)
    }

    @Test(arguments: [#"{}"#, #"{"state":"new"}"#, #"{"state":"interrupted","reason":7,"retryable":true}"#])
    func undecodableReplyIsNil(_ input: String) {
        #expect(ObsidianStatusPayload(state: Data(input.utf8)) == nil)
    }
}
