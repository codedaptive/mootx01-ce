// Tests LanStatusPayload(state: Data), a failable initializer over structuredContent.
import Foundation
import Testing
@testable import MootManager

@Suite struct LanStatusPayloadTests {
    @Test(arguments: [
        (#"{"state":"stopped","extra":"drop"}"#, #"{"state":"stopped"}"#),
        (#"{"state":"starting"}"#, #"{"state":"starting"}"#),
        (#"{"state":"active","endpoint":"https://lan.example","authentication":"valid"}"#, #"{"state":"active","endpoint":"https://lan.example","authentication":"valid"}"#),
        (#"{"state":"active","endpoint":"https://lan.example","authentication":"expired"}"#, #"{"state":"active","endpoint":"https://lan.example","authentication":"expired"}"#),
        (#"{"state":"active","endpoint":"https://lan.example","authentication":"notObtained"}"#, #"{"state":"active","endpoint":"https://lan.example","authentication":"notObtained"}"#),
        (#"{"state":"interrupted","reason":"lan-network-unavailable"}"#, #"{"state":"interrupted","reason":"lan-network-unavailable"}"#),
        (#"{"state":"blocked","reason":"private text"}"#, #"{"state":"blocked","reason":"unknown"}"#),
        (#"{"state":"failed","reason":"encode-failed"}"#, #"{"state":"failed","reason":"unknown"}"#)
    ])
    func variantEncodesContractShape(input: String, expected: String) throws {
        let value = try #require(LanStatusPayload(state: Data(input.utf8)))
        let actual = try #require(JSONSerialization.jsonObject(with: JSONEncoder().encode(value)) as? NSDictionary)
        let wanted = try #require(JSONSerialization.jsonObject(with: Data(expected.utf8)) as? NSDictionary)
        #expect(actual == wanted)
    }

    @Test(arguments: [#"{}"#, #"{"state":"unknown"}"#, #"{"state":"active","endpoint":7}"#])
    func undecodableReplyIsNil(_ input: String) {
        #expect(LanStatusPayload(state: Data(input.utf8)) == nil)
    }
}
