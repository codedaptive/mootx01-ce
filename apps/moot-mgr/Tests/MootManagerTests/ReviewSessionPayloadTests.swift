import Foundation
import Testing
@testable import MootManager

@Suite struct ReviewSessionPayloadTests {
    @Test func decodesAndDropsSourceEstateState() throws {
        let input = #"{"id":"s","kind":"morning","generatedAt":"now","sourceEstateState":"private","sections":[],"actions":[],"duplicateGroups":[],"completionStatus":{"state":"inProgress"},"extra":"drop"}"#
        let value = try JSONDecoder().decode(ReviewSessionPayload.self, from: Data(input.utf8))
        let actual = try #require(JSONSerialization.jsonObject(with: JSONEncoder().encode(value)) as? NSDictionary)
        #expect(actual == ["id":"s", "kind":"morning", "generatedAt":"now", "sections":[], "actions":[], "duplicateGroups":[], "completionStatus":["state":"inProgress"]] as NSDictionary)
    }
    @Test(arguments: [
        "{}",
        #"{"id":"s","kind":"unknown","generatedAt":"now","sourceEstateState":"ready","sections":[],"actions":[],"duplicateGroups":[],"completionStatus":{"state":"notStarted"}}"#,
        #"{"id":"s","kind":"morning","generatedAt":"now","sourceEstateState":"ready","sections":[],"actions":[],"duplicateGroups":[]}"#,
        #"{"id":"s","kind":"morning","generatedAt":"now","sourceEstateState":"ready","sections":7,"actions":[],"duplicateGroups":[],"completionStatus":{"state":"notStarted"}}"#
    ])
    func rejectsInvalid(_ input: String) {
        #expect((try? JSONDecoder().decode(ReviewSessionPayload.self, from: Data(input.utf8))) == nil)
    }
}
