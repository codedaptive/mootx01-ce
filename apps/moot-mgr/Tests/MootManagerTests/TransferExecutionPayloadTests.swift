// Tests TransferExecutionPayload(action: String, state: Data), a failable initializer over structuredContent.
import Foundation
import Testing
@testable import MootManager

@Suite struct TransferExecutionPayloadTests {
    @Test(arguments: [
        (#"import-execute"#, #"{}"#, #"{"action":"import-execute"}"#),
        (#"export-execute"#, #"{}"#, #"{"action":"export-execute"}"#),
        (#"import-execute"#, #"{"outcome":"submitted","jobID":"job-J","title":"secret"}"#, #"{"action":"import-execute","outcome":"submitted","jobId":"job-J"}"#),
        (#"export-execute"#, #"{"outcome":"denied","reason":"plan-stale"}"#, #"{"action":"export-execute","outcome":"denied","reason":"plan-stale"}"#),
        (#"export-execute"#, #"{"outcome":"failed","reason":"destination-exists"}"#, #"{"action":"export-execute","outcome":"failed","reason":"destination-exists"}"#),
        (#"import-execute"#, #"{"outcome":"failed","reason":"encode-failed"}"#, #"{"action":"import-execute","outcome":"failed","reason":"unknown"}"#)
    ])
    func variantEncodesContractShape(action: String, input: String, expected: String) throws {
        let value = try #require(TransferExecutionPayload(action: action, state: Data(input.utf8)))
        let actual = try #require(JSONSerialization.jsonObject(with: JSONEncoder().encode(value)) as? NSDictionary)
        let wanted = try #require(JSONSerialization.jsonObject(with: Data(expected.utf8)) as? NSDictionary)
        #expect(actual == wanted)
    }

    @Test(arguments: [#"{"outcome":"new"}"#, #"{"outcome":"submitted","jobID":7}"#])
    func undecodableReplyIsNil(_ input: String) {
        #expect(TransferExecutionPayload(action: "import-execute", state: Data(input.utf8)) == nil)
    }
}
