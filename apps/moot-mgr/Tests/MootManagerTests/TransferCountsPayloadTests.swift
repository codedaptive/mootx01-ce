// Tests TransferCountsPayload, decoded from a TransferCounts object.
import Foundation
import Testing
@testable import MootManager

@Suite struct TransferCountsPayloadTests {
    @Test func decodesFiveCountsAndDropsOtherKeys() throws {
        let value = try JSONDecoder().decode(TransferCountsPayload.self, from: Data(#"{"transferred":4,"skipped":3,"conflicted":2,"excluded":1,"failed":0,"title":"secret"}"#.utf8))
        let actual = try #require(JSONSerialization.jsonObject(with: JSONEncoder().encode(value)) as? NSDictionary)
        #expect(actual == ["transferred": 4, "skipped": 3, "conflicted": 2, "excluded": 1, "failed": 0] as NSDictionary)
    }

    @Test(arguments: [#"{"transferred":1,"skipped":0,"conflicted":0,"excluded":0}"#,
                      #"{"transferred":1,"skipped":0,"conflicted":0,"excluded":0,"failed":-1}"#,
                      #"{"transferred":"1","skipped":0,"conflicted":0,"excluded":0,"failed":0}"#])
    func missingNegativeOrMistypedCountFails(_ input: String) {
        #expect(throws: DecodingError.self) { try JSONDecoder().decode(TransferCountsPayload.self, from: Data(input.utf8)) }
    }
}
