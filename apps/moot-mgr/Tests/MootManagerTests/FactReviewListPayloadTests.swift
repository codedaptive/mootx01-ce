import Foundation
import Testing
@testable import MootManager

@Suite struct FactReviewListPayloadTests {
    @Test func provisionalRowsAndCompletenessAreEncoded() throws {
        let data = Data(#"{"facts":[{"fact_id":"f1","subject":"s","predicate":"p","object":"o","event_time":"t","provisional":true,"source_memory_id":"m","evidence_quote":"q"},{"fact_id":"f2","subject":"s2","predicate":"p2","object":"o2","event_time":"t2","provisional":true},{"fact_id":"f3","subject":"s3","predicate":"p3","object":"o3","event_time":"t3","provisional":false}],"enumerationComplete":false}"#.utf8)
        let payload = try #require(FactReviewListPayload(data: data, reply: "ignored"))
        let object = try #require(JSONSerialization.jsonObject(with: JSONEncoder().encode(payload)) as? NSDictionary)
        let expected: NSDictionary = ["facts": [["factId":"f1","subject":"s","predicate":"p","object":"o","eventTime":"t","sourceMemoryId":"m","evidenceQuote":"q"],["factId":"f2","subject":"s2","predicate":"p2","object":"o2","eventTime":"t2"]], "complete": false]
        #expect(object == expected)
    }
    @Test func absentCompletenessDefaultsTrue() throws {
        let payload = try #require(FactReviewListPayload(data: Data(#"{"facts":[]}"#.utf8), reply: ""))
        let object = try #require(JSONSerialization.jsonObject(with: JSONEncoder().encode(payload)) as? NSDictionary)
        #expect(object == ["facts": [], "complete": true] as NSDictionary)
    }
    /// `count` facts, the last one not provisional, so the raw count is one more
    /// than the facts moot-mgr keeps.
    private func facts(_ count: Int, enumerationComplete: Bool? = nil) -> Data {
        let rows = (0..<count).map { #"{"fact_id":"f\#($0)","subject":"s","predicate":"p","object":"o","event_time":"t","provisional":\#($0 < count - 1)}"# }
        let tail = enumerationComplete.map { #","enumerationComplete":\#($0)"# } ?? ""
        return Data(#"{"facts":[\#(rows.joined(separator: ","))]\#(tail)}"#.utf8)
    }
    @Test func rawListAtTheLimitIsIncomplete() throws {
        let payload = try #require(FactReviewListPayload(data: facts(500), reply: ""))
        #expect(payload.facts.count == 499)
        #expect(payload.complete == false)
    }
    @Test func rawListBelowTheLimitIsComplete() throws {
        let payload = try #require(FactReviewListPayload(data: facts(499), reply: ""))
        #expect(payload.facts.count == 498)
        #expect(payload.complete == true)
    }
    @Test func enumerationCompleteWinsOverTheCount() throws {
        #expect(try #require(FactReviewListPayload(data: facts(2, enumerationComplete: false), reply: "")).complete == false)
        #expect(try #require(FactReviewListPayload(data: facts(500, enumerationComplete: true), reply: "")).complete == true)
    }
    @Test(arguments: [#"{}"#, #"{"facts":[{"fact_id":"f","subject":"s","predicate":"p","object":"o","event_time":"t"}]}"#, #"{"facts":[{"fact_id":4,"subject":"s","predicate":"p","object":"o","event_time":"t","provisional":true}]}"#])
    func invalidRequiredFieldsAreRejected(json: String) {
        #expect(FactReviewListPayload(data: Data(json.utf8), reply: "") == nil)
    }
}
