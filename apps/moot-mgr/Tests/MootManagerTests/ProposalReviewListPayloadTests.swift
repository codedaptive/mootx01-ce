import Foundation
import Testing
@testable import MootManager

@Suite struct ProposalReviewListPayloadTests {
    @Test func exactShapeAndOptionalFields() throws {
        let data = Data(#"{"edges":[{"tunnel_id":"t1","kind":"k","lifecycle":"proposed","from_id":"a","to_id":"b"},{"tunnel_id":"t2","kind":"k2","lifecycle":"active"}]}"#.utf8)
        let payload = try #require(ProposalReviewListPayload(data: data, reply: "ignored"))
        let object = try #require(JSONSerialization.jsonObject(with: JSONEncoder().encode(payload)) as? NSDictionary)
        let expected: NSDictionary = ["edges": [["tunnelId":"t1","kind":"k","lifecycle":"proposed","fromId":"a","toId":"b"],["tunnelId":"t2","kind":"k2","lifecycle":"active"]], "complete": true]
        #expect(object == expected)
    }
    private func edges(_ count: Int) -> Data {
        let rows = (0..<count).map { #"{"tunnel_id":"t\#($0)","kind":"k","lifecycle":"proposed"}"# }
        return Data(#"{"edges":[\#(rows.joined(separator: ","))]}"#.utf8)
    }
    @Test func listBelowTheLimitIsComplete() throws {
        let payload = try #require(ProposalReviewListPayload(data: edges(499), reply: ""))
        let object = try #require(JSONSerialization.jsonObject(with: JSONEncoder().encode(payload)) as? NSDictionary)
        #expect(object["complete"] as? Bool == true)
        #expect((object["edges"] as? [Any])?.count == 499)
    }
    @Test func listAtTheLimitIsIncomplete() throws {
        let payload = try #require(ProposalReviewListPayload(data: edges(500), reply: ""))
        let object = try #require(JSONSerialization.jsonObject(with: JSONEncoder().encode(payload)) as? NSDictionary)
        #expect(object["complete"] as? Bool == false)
        #expect((object["edges"] as? [Any])?.count == 500)
    }
    @Test(arguments: [#"{}"#, #"{"edges":[{"tunnel_id":"t","kind":"k"}]}"#, #"{"edges":[{"tunnel_id":1,"kind":"k","lifecycle":"active"}]}"#])
    func invalidRequiredFieldsAreRejected(json: String) {
        #expect(ProposalReviewListPayload(data: Data(json.utf8), reply: "") == nil)
    }
}
