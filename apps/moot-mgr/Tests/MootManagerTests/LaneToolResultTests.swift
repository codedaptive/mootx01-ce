import Foundation
import Testing
@testable import MootManager

@Suite struct LaneToolResultTests {
    @Test(arguments: ["[]", "null", "not json", #"{"structuredContent":{"data":[]}}"#, #"{"structuredContent":{"data":null}}"#])
    func invalidResultIsNil(json: String) {
        #expect(LaneToolResult.read(Data(json.utf8)) == nil)
    }

    @Test func objectDataAndReplyArePreserved() throws {
        let result = LaneToolResult.read(Data(#"{"structuredContent":{"data":{"value":7}},"content":[{"text":"verbatim"}]}"#.utf8))
        guard case let .ok(data, reply) = result else { Issue.record("expected ok"); return }
        #expect(reply == "verbatim")
        let object = try #require(JSONSerialization.jsonObject(with: data) as? [String: Int])
        #expect(object == ["value": 7])
    }

    @Test func missingReplyIsEmpty() {
        let result = LaneToolResult.read(Data(#"{"structuredContent":{"data":{}}}"#.utf8))
        guard case let .ok(_, reply) = result else { Issue.record("expected ok"); return }
        #expect(reply == "")
    }

    @Test(arguments: [#"{"structuredContent":{"surface_version":"v2","tool":"moot_review_fact","meta":{}},"content":[{"text":"done"}]}"#, #"{"structuredContent":{}}"#, #"{}"#])
    func missingDataOnSuccessIsEmptyObject(json: String) throws {
        guard case let .ok(data, _) = LaneToolResult.read(Data(json.utf8)) else { Issue.record("expected ok"); return }
        let object = try #require(JSONSerialization.jsonObject(with: data) as? [String: Any])
        #expect(object.isEmpty)
    }

    @Test func refusalKeepsOnlyValidCode() {
        let secret = "private refusal message"
        let result = LaneToolResult.read(Data(#"{"isError":true,"structuredContent":{"error":{"code":"not_allowed","message":"private refusal message"}}}"#.utf8))
        #expect(result == .refused(code: "not_allowed"))
        #expect(!String(describing: result).contains(secret))
    }

    @Test(arguments: ["UPPER", String(repeating: "a", count: 65), "", "bad-code"])
    func invalidRefusalCodeBecomesUnknown(code: String) throws {
        let data = try JSONSerialization.data(withJSONObject: ["isError": true, "structuredContent": ["error": ["code": code, "message": "secret"]]])
        #expect(LaneToolResult.read(data) == .refused(code: "unknown"))
    }

    @Test func missingRefusalCodeBecomesUnknown() {
        #expect(LaneToolResult.read(Data(#"{"isError":true}"#.utf8)) == .refused(code: "unknown"))
    }
}
