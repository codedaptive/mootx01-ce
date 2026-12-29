// Tests ExportScopePayload, decoded from an ExportScope object.
import Foundation
import Testing
@testable import MootManager

@Suite struct ExportScopePayloadTests {
    @Test(arguments: [
        (#"{"scopeToken":"S","candidateCount":0,"description":"All currently export-eligible records"}"#, #"{"scopeToken":"S","candidateCount":0,"description":"All currently export-eligible records"}"#),
        (#"{"scopeToken":"S","candidateCount":3,"description":"all currently export-eligible records"}"#, #"{"scopeToken":"S","candidateCount":3}"#),
        (#"{"scopeToken":"S","candidateCount":3,"description":7}"#, #"{"scopeToken":"S","candidateCount":3}"#),
        (#"{"scopeToken":"S","candidateCount":3}"#, #"{"scopeToken":"S","candidateCount":3}"#)
    ])
    func descriptionIsKeptOnlyWhenItIsTheDaemonsLiteral(input: String, expected: String) throws {
        let value = try JSONDecoder().decode(ExportScopePayload.self, from: Data(input.utf8))
        let actual = try #require(JSONSerialization.jsonObject(with: JSONEncoder().encode(value)) as? NSDictionary)
        let wanted = try #require(JSONSerialization.jsonObject(with: Data(expected.utf8)) as? NSDictionary)
        #expect(actual == wanted)
    }

    @Test(arguments: [#"{"scopeToken":"","candidateCount":1}"#, #"{"scopeToken":"S","candidateCount":-1}"#, #"{"candidateCount":1}"#])
    func emptyTokenOrNegativeCountFails(_ input: String) {
        #expect(throws: DecodingError.self) { try JSONDecoder().decode(ExportScopePayload.self, from: Data(input.utf8)) }
    }
}
