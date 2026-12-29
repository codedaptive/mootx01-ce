// Tests TransferPlanDetailPayload, decoded from a TransferPlan object.
import Foundation
import Testing
@testable import MootManager

@Suite struct TransferPlanDetailPayloadTests {
    private func plan(format: String = #"{"name":"MOOT JSON","recognized":true}"#, conflicts: Int = 1, token: String = "T") -> Data {
        Data(#"{"format":\#(format),"candidateCount":5,"conflictCount":\#(conflicts),"invalidCount":0,"policyExclusionCount":2,"estimatedTransferCount":3,"executionPermitted":false,"planToken":"\#(token)","title":"secret"}"#.utf8)
    }

    @Test func flattensFormatAndDropsOtherKeys() throws {
        let value = try JSONDecoder().decode(TransferPlanDetailPayload.self, from: plan(format: #"{"name":"a record title","recognized":false}"#))
        let actual = try #require(JSONSerialization.jsonObject(with: JSONEncoder().encode(value)) as? NSDictionary)
        #expect(actual == ["format": "unknown", "recognized": false, "candidateCount": 5, "conflictCount": 1,
                           "invalidCount": 0, "policyExclusionCount": 2, "estimatedTransferCount": 3,
                           "executionPermitted": false, "planToken": "T"] as NSDictionary)
    }

    @Test func negativeCountOrEmptyTokenFails() {
        #expect(throws: DecodingError.self) { try JSONDecoder().decode(TransferPlanDetailPayload.self, from: plan(conflicts: -1)) }
        #expect(throws: DecodingError.self) { try JSONDecoder().decode(TransferPlanDetailPayload.self, from: plan(token: "")) }
    }
}
