// Tests TransferSourcePayload(action: String, state: Data), a failable initializer over structuredContent.
import Foundation
import Testing
@testable import MootManager

@Suite struct TransferSourcePayloadTests {
    @Test(arguments: [
        (#"import-source"#, #"{}"#, #"{"action":"import-source"}"#),
        (#"import-source"#, #"{"outcome":"selected","format":{"name":"MOOT JSON","recognized":true},"title":"secret","content":"secret","text":"secret","path":"/private"}"#, #"{"action":"import-source","outcome":"selected","format":"MOOT JSON","recognized":true}"#),
        (#"import-source"#, #"{"outcome":"selected","format":{"name":"Unknown","recognized":false}}"#, #"{"action":"import-source","outcome":"selected","format":"Unknown","recognized":false}"#),
        (#"import-source"#, #"{"outcome":"selected","format":{"name":"sensitive text","recognized":true}}"#, #"{"action":"import-source","outcome":"selected","format":"unknown","recognized":true}"#),
        (#"import-source"#, #"{"outcome":"denied","reason":"policy-refused"}"#, #"{"action":"import-source","outcome":"denied","reason":"policy-refused"}"#),
        (#"import-source"#, #"{"outcome":"denied","reason":"encode-failed"}"#, #"{"action":"import-source","outcome":"denied","reason":"unknown"}"#),
        (#"import-source"#, #"{"outcome":"failed","reason":"daemon-blocked"}"#, #"{"action":"import-source","outcome":"failed","reason":"daemon-blocked"}"#),
        (#"import-source"#, #"{"outcome":"failed","reason":"private text"}"#, #"{"action":"import-source","outcome":"failed","reason":"unknown"}"#)
    ])
    func variantEncodesContractShape(action: String, input: String, expected: String) throws {
        let value = try #require(TransferSourcePayload(action: action, state: Data(input.utf8)))
        let actual = try #require(JSONSerialization.jsonObject(with: JSONEncoder().encode(value)) as? NSDictionary)
        let wanted = try #require(JSONSerialization.jsonObject(with: Data(expected.utf8)) as? NSDictionary)
        #expect(actual == wanted)
    }

    @Test(arguments: [#"{"outcome":"new"}"#, #"{"outcome":"selected","format":7}"#])
    func undecodableReplyIsNil(_ input: String) {
        #expect(TransferSourcePayload(action: "import-source", state: Data(input.utf8)) == nil)
    }
}
