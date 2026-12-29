// Tests ObsidianAuthorizationPayload(state: Data), a failable initializer over structuredContent.
import Foundation
import Testing
@testable import MootManager

@Suite struct ObsidianAuthorizationPayloadTests {
    @Test(arguments: [
        (#"{"state":"missing"}"#, #"{"state":"missing"}"#),
        (#"{"state":"valid","vaultURL":"file:///private/vault","displayName":"Vault"}"#, #"{"state":"valid","displayName":"Vault"}"#),
        (#"{"state":"needsRenewal","vaultURL":"file:///private/vault","displayName":"Vault","reason":"vault-access-revoked"}"#, #"{"state":"needsRenewal","displayName":"Vault","reason":"vault-access-revoked"}"#),
        (#"{"state":"needsRenewal","vaultURL":"file:///private/vault","displayName":"Vault","reason":"encode-failed"}"#, #"{"state":"needsRenewal","displayName":"Vault","reason":"unknown"}"#)
    ])
    func variantEncodesContractShape(input: String, expected: String) throws {
        let value = try #require(ObsidianAuthorizationPayload(state: Data(input.utf8)))
        let actual = try #require(JSONSerialization.jsonObject(with: JSONEncoder().encode(value)) as? NSDictionary)
        let wanted = try #require(JSONSerialization.jsonObject(with: Data(expected.utf8)) as? NSDictionary)
        #expect(actual == wanted)
    }

    @Test(arguments: [#"{}"#, #"{"state":"invalid"}"#, #"{"state":"valid","displayName":7}"#])
    func undecodableReplyIsNil(_ input: String) {
        #expect(ObsidianAuthorizationPayload(state: Data(input.utf8)) == nil)
    }
}
