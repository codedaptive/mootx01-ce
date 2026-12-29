// Tests TransferPlanPayload(action: String, state: Data), a failable initializer over structuredContent.
import Foundation
import Testing
@testable import MootManager

@Suite struct TransferPlanPayloadTests {
    @Test(arguments: [
        (#"import-plan"#, #"{}"#, #"{"action":"import-plan"}"#),
        (#"export-plan"#, #"{}"#, #"{"action":"export-plan"}"#),
        (#"import-plan"#, #"{"outcome":"planned","plan":{"format":{"name":"MOOT JSON","recognized":true},"candidateCount":3,"conflictCount":1,"invalidCount":0,"policyExclusionCount":1,"estimatedTransferCount":2,"executionPermitted":true,"planToken":"T","title":"secret","content":"secret","text":"secret","path":"/private"}}"#, #"{"action":"import-plan","outcome":"planned","plan":{"format":"MOOT JSON","recognized":true,"candidateCount":3,"conflictCount":1,"invalidCount":0,"policyExclusionCount":1,"estimatedTransferCount":2,"executionPermitted":true,"planToken":"T"}}"#),
        (#"export-plan"#, #"{"outcome":"denied","reason":"policy-refused"}"#, #"{"action":"export-plan","outcome":"denied","reason":"policy-refused"}"#),
        (#"import-plan"#, #"{"outcome":"failed","reason":"encode-failed"}"#, #"{"action":"import-plan","outcome":"failed","reason":"unknown"}"#)
    ])
    func variantEncodesContractShape(action: String, input: String, expected: String) throws {
        let value = try #require(TransferPlanPayload(action: action, state: Data(input.utf8)))
        let actual = try #require(JSONSerialization.jsonObject(with: JSONEncoder().encode(value)) as? NSDictionary)
        let wanted = try #require(JSONSerialization.jsonObject(with: Data(expected.utf8)) as? NSDictionary)
        #expect(actual == wanted)
    }

    @Test(arguments: [#"{"outcome":"new"}"#, #"{"outcome":"planned","plan":7}"#])
    func undecodableReplyIsNil(_ input: String) {
        #expect(TransferPlanPayload(action: "import-plan", state: Data(input.utf8)) == nil)
    }
}
