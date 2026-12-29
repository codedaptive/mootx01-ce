import Foundation
import Testing
@testable import MootManager

@Suite struct ContradictionsPayloadTests {
    @Test func encodesRowsAndAllCounts() throws {
        let data = Data(#"{"contradictsTunnels":[{"id":"t1","lifecycle":"active","sourceDrawerId":"s","targetDrawerId":"d"},{"id":"t2","lifecycle":"proposed"}],"conflictingFacts":[{"subject":"s","predicate":"p","objects":["a","b"]}],"totalContradictionCount":4,"totalConflictingFactGroupCount":3,"withheldContradictionCount":2,"withheldConflictingFactGroupCount":1}"#.utf8)
        let payload = try #require(ContradictionsPayload(data: data, reply: "ignored"))
        let object = try #require(JSONSerialization.jsonObject(with: JSONEncoder().encode(payload)) as? NSDictionary)
        let expected: NSDictionary = ["tunnels": [["id":"t1","lifecycle":"active","sourceDrawerId":"s","targetDrawerId":"d"],["id":"t2","lifecycle":"proposed"]], "conflictingFacts": [["subject":"s","predicate":"p","objects":["a","b"]]], "totalContradictionCount":4, "totalConflictingFactGroupCount":3, "withheldContradictionCount":2, "withheldConflictingFactGroupCount":1]
        #expect(object == expected)
    }
    @Test(arguments: [#"{}"#, #"{"contradictsTunnels":[],"conflictingFacts":[],"totalContradictionCount":0,"totalConflictingFactGroupCount":0,"withheldContradictionCount":0}"#, #"{"contradictsTunnels":[{}],"conflictingFacts":[],"totalContradictionCount":0,"totalConflictingFactGroupCount":0,"withheldContradictionCount":0,"withheldConflictingFactGroupCount":0}"#])
    func invalidRequiredFieldsAreRejected(json: String) {
        #expect(ContradictionsPayload(data: Data(json.utf8), reply: "") == nil)
    }
}
