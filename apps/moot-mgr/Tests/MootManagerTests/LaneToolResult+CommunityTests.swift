import Foundation
import Testing
@testable import MootManager

@Suite struct LaneToolResultCommunityTests {
    @Test func structuredContentIsTheWholeStateAndTextsJoin() throws {
        let result = LaneToolResult.readCommunity(Data(#"{"structuredContent":{"state":"blocked","reason":"daemon-blocked"},"content":[{"type":"text","text":"first"},{"type":"text","text":"second"}]}"#.utf8))
        guard case let .ok(data, reply) = result else { Issue.record("expected ok"); return }
        #expect(try JSONSerialization.jsonObject(with: data) as? NSDictionary == ["state":"blocked", "reason":"daemon-blocked"] as NSDictionary)
        #expect(reply == "first\nsecond")
    }

    @Test func envelopeOnlyHasEmptyObjectAndReply() throws {
        guard case let .ok(data, reply) = LaneToolResult.readCommunity(Data(#"{"content":[{"type":"text","text":"done"}]}"#.utf8)) else { Issue.record("expected ok"); return }
        #expect(try JSONSerialization.jsonObject(with: data) as? NSDictionary == [:] as NSDictionary)
        #expect(reply == "done")
    }

    @Test func missingTextIsEmpty() {
        guard case let .ok(_, reply) = LaneToolResult.readCommunity(Data(#"{"structuredContent":{}}"#.utf8)) else { Issue.record("expected ok"); return }
        #expect(reply == "")
    }

    @Test(arguments: ["[]", "null", "bad", #"{"structuredContent":null}"#, #"{"structuredContent":[]}"#, #"{"structuredContent":"text"}"#])
    func invalidObjectsAreRejected(json: String) {
        #expect(LaneToolResult.readCommunity(Data(json.utf8)) == nil)
    }

    @Test(arguments: ["valid_code9", String(repeating: "a", count: 64)])
    func validRefusalCodeIsKept(code: String) throws {
        let json = try JSONSerialization.data(withJSONObject: ["isError":true, "structuredContent":["error":["code":code]]])
        #expect(LaneToolResult.readCommunity(json) == .refused(code: code))
    }

    @Test(arguments: ["", "UPPER", "bad-code", String(repeating: "a", count: 65)])
    func invalidRefusalCodeIsUnknown(code: String) throws {
        let json = try JSONSerialization.data(withJSONObject: ["isError":true, "structuredContent":["error":["code":code]]])
        #expect(LaneToolResult.readCommunity(json) == .refused(code: "unknown"))
    }

    @Test func missingRefusalCodeIsUnknown() {
        #expect(LaneToolResult.readCommunity(Data(#"{"isError":true}"#.utf8)) == .refused(code: "unknown"))
    }
}
