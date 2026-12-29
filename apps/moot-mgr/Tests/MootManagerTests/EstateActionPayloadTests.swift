import Foundation
import Testing
@testable import MootManager

@Suite struct EstateActionPayloadTests {
    @Test func envelopeOnlyOmitsLifecycle() throws {
        let payload = EstateActionPayload(action: "create", target: "Home", lifecycle: nil)
        let object = try #require(JSONSerialization.jsonObject(with: JSONEncoder().encode(payload)) as? NSDictionary)
        #expect(object == ["action":"create", "target":"Home"] as NSDictionary)
    }

    @Test func stateIsEncodedAsLifecycle() throws {
        let state = try #require(EstateLifecyclePayload(state: Data(#"{"state":"blocked","reason":"migration-interrupted"}"#.utf8)))
        let payload = EstateActionPayload(action: "migrate", target: "abcdef12-1234-5678-9abc-def012345678", lifecycle: state)
        let object = try #require(JSONSerialization.jsonObject(with: JSONEncoder().encode(payload)) as? NSDictionary)
        #expect(object == ["action":"migrate", "target":"abcdef12-1234-5678-9abc-def012345678", "lifecycle":["state":"blocked", "reason":"migration-interrupted"]] as NSDictionary)
    }
}
