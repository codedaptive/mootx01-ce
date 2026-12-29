// Tests ExportScopesPayload(state: Data), a failable initializer over structuredContent.
import Foundation
import Testing
@testable import MootManager

@Suite struct ExportScopesPayloadTests {
    @Test(arguments: [
        (#"{"scopes":[]}"#, #"{"scopes":[]}"#),
        (#"{"scopes":[{"scopeToken":"eligible-all","candidateCount":2,"description":"All currently export-eligible records","text":"secret"}]}"#, #"{"scopes":[{"scopeToken":"eligible-all","candidateCount":2,"description":"All currently export-eligible records"}]}"#),
        (#"{"scopes":[{"scopeToken":"S","candidateCount":1,"description":"private title"}]}"#, #"{"scopes":[{"scopeToken":"S","candidateCount":1}]}"#)
    ])
    func variantEncodesContractShape(input: String, expected: String) throws {
        let value = try #require(ExportScopesPayload(state: Data(input.utf8)))
        let actual = try #require(JSONSerialization.jsonObject(with: JSONEncoder().encode(value)) as? NSDictionary)
        let wanted = try #require(JSONSerialization.jsonObject(with: Data(expected.utf8)) as? NSDictionary)
        #expect(actual == wanted)
    }

    @Test(arguments: [#"{}"#, #"{"scopes":7}"#, #"{"scopes":[{"scopeToken":"S","candidateCount":-1,"description":"x"}]}"#])
    func undecodableReplyIsNil(_ input: String) {
        #expect(ExportScopesPayload(state: Data(input.utf8)) == nil)
    }
}
