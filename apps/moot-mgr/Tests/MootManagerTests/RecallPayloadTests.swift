import Foundation
import Testing
@testable import MootManager

@Suite struct RecallPayloadTests {
    @Test func encodesOnlyContractFields() throws {
        let data = Data(#"{"results":[{"memory_id":"m1","event_time":"today","score":0.75,"subject":"subject","excerpt":"excerpt","context":"context","provenance":"source","fetch":"drop"},{"memory_id":"m2","event_time":"then","score":1}],"answer":"drop"}"#.utf8)
        let payload = try #require(RecallPayload(data: data, reply: "reply"))
        let object = try #require(JSONSerialization.jsonObject(with: JSONEncoder().encode(payload)) as? NSDictionary)
        let expected: NSDictionary = ["reply": "reply", "results": [["memoryId": "m1", "eventTime": "today", "score": 0.75, "subject": "subject", "excerpt": "excerpt", "context": "context", "provenance": "source"], ["memoryId": "m2", "eventTime": "then", "score": 1]]]
        #expect(object == expected)
    }
    @Test(arguments: [#"{}"#, #"{"results":[{"event_time":"t","score":1}]}"#, #"{"results":[{"memory_id":"m","event_time":"t","score":"1"}]}"#])
    func missingOrWrongRequiredFieldsAreRejected(json: String) {
        #expect(RecallPayload(data: Data(json.utf8), reply: "") == nil)
    }
}
