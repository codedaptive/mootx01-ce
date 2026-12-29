// Tests TransferDestinationPayload(action: String, state: Data), a failable initializer over structuredContent.
import Foundation
import Testing
@testable import MootManager

@Suite struct TransferDestinationPayloadTests {
    @Test(arguments: [
        (#"export-destination"#, #"{}"#, #"{"action":"export-destination"}"#),
        (#"export-destination"#, #"{"outcome":"selected"}"#, #"{"action":"export-destination","outcome":"selected"}"#),
        (#"export-destination"#, #"{"outcome":"denied","reason":"permission-revoked"}"#, #"{"action":"export-destination","outcome":"denied","reason":"permission-revoked"}"#),
        (#"export-destination"#, #"{"outcome":"denied","reason":"private"}"#, #"{"action":"export-destination","outcome":"denied","reason":"unknown"}"#),
        (#"export-destination"#, #"{"outcome":"failed","reason":"daemon-blocked"}"#, #"{"action":"export-destination","outcome":"failed","reason":"daemon-blocked"}"#),
        (#"export-destination"#, #"{"outcome":"failed","reason":"private"}"#, #"{"action":"export-destination","outcome":"failed","reason":"unknown"}"#)
    ])
    func variantEncodesContractShape(action: String, input: String, expected: String) throws {
        let value = try #require(TransferDestinationPayload(action: action, state: Data(input.utf8)))
        let actual = try #require(JSONSerialization.jsonObject(with: JSONEncoder().encode(value)) as? NSDictionary)
        let wanted = try #require(JSONSerialization.jsonObject(with: Data(expected.utf8)) as? NSDictionary)
        #expect(actual == wanted)
    }

    @Test(arguments: [#"{"outcome":"new"}"#, #"{"outcome":"denied","reason":7}"#])
    func undecodableReplyIsNil(_ input: String) {
        #expect(TransferDestinationPayload(action: "export-destination", state: Data(input.utf8)) == nil)
    }
}
