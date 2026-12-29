// Tests ObsidianActionPayload(action: String, state: Data), a failable initializer over structuredContent.
import Foundation
import Testing
@testable import MootManager

@Suite struct ObsidianActionPayloadTests {
    @Test(arguments: [
        (#"select-vault"#, #"{}"#, #"{"action":"select-vault"}"#),
        (#"enable"#, #"{}"#, #"{"action":"enable"}"#),
        (#"disable"#, #"{}"#, #"{"action":"disable"}"#),
        (#"retry"#, #"{}"#, #"{"action":"retry"}"#),
        (#"select-vault"#, #"{"outcome":"selected","vaultURL":"file:///private/vault","displayName":"Vault","action":"forged"}"#, #"{"action":"select-vault","outcome":"selected","displayName":"Vault"}"#),
        (#"select-vault"#, #"{"outcome":"denied","reason":"vault-access-revoked"}"#, #"{"action":"select-vault","outcome":"denied","reason":"vault-access-revoked"}"#),
        (#"enable"#, #"{"outcome":"enabled"}"#, #"{"action":"enable","outcome":"enabled"}"#),
        (#"enable"#, #"{"outcome":"refused","reason":"private"}"#, #"{"action":"enable","outcome":"refused","reason":"unknown"}"#),
        (#"enable"#, #"{"outcome":"failed","reason":"encode-failed"}"#, #"{"action":"enable","outcome":"failed","reason":"unknown"}"#),
        (#"disable"#, #"{"outcome":"disabledOnly"}"#, #"{"action":"disable","outcome":"disabledOnly"}"#),
        (#"disable"#, #"{"outcome":"disabledAndRemoved"}"#, #"{"action":"disable","outcome":"disabledAndRemoved"}"#),
        (#"disable"#, #"{"outcome":"failed","reason":"unexpected-failure"}"#, #"{"action":"disable","outcome":"failed","reason":"unexpected-failure"}"#),
        (#"retry"#, #"{"outcome":"restarted"}"#, #"{"action":"retry","outcome":"restarted"}"#),
        (#"retry"#, #"{"outcome":"refused","reason":"sync-not-retryable"}"#, #"{"action":"retry","outcome":"refused","reason":"sync-not-retryable"}"#),
        (#"retry"#, #"{"outcome":"failed","reason":"unexpected-failure"}"#, #"{"action":"retry","outcome":"failed","reason":"unexpected-failure"}"#)
    ])
    func variantEncodesContractShape(action: String, input: String, expected: String) throws {
        let value = try #require(ObsidianActionPayload(action: action, state: Data(input.utf8)))
        let actual = try #require(JSONSerialization.jsonObject(with: JSONEncoder().encode(value)) as? NSDictionary)
        let wanted = try #require(JSONSerialization.jsonObject(with: Data(expected.utf8)) as? NSDictionary)
        #expect(actual == wanted)
    }

    @Test(arguments: [#"{"outcome":"new"}"#, #"{"outcome":"selected","displayName":7}"#])
    func undecodableReplyIsNil(_ input: String) {
        #expect(ObsidianActionPayload(action: "select-vault", state: Data(input.utf8)) == nil)
    }
}
