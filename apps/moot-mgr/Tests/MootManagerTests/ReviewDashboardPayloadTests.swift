import Foundation
import Testing
@testable import MootManager

@Suite struct ReviewDashboardPayloadTests {
    @Test func allModesDecodeAndDropUnknownKeys() throws {
        let input = #"{"modes":[{"kind":"morning","status":"available","extra":1},{"kind":"weekly","status":"due"},{"kind":"endOfDay","status":"inProgress","sessionID":"s"},{"kind":"morning","status":"completed","receipt":{"sessionID":"s","completedAt":"now","summary":"Done"}},{"kind":"weekly","status":"blocked","reason":"Secret drawer text"}],"extra":1}"#
        let expected = #"{"modes":[{"kind":"morning","status":"available"},{"kind":"weekly","status":"due"},{"kind":"endOfDay","status":"inProgress","sessionId":"s"},{"kind":"morning","status":"completed","receipt":{"sessionId":"s","completedAt":"now","summary":"Done"}},{"kind":"weekly","status":"blocked","reason":"unknown"}]}"#
        let value = try #require(ReviewDashboardPayload(state: Data(input.utf8)))
        let actual = try #require(JSONSerialization.jsonObject(with: JSONEncoder().encode(value)) as? NSDictionary)
        let wanted = try #require(JSONSerialization.jsonObject(with: Data(expected.utf8)) as? NSDictionary)
        #expect(actual == wanted)
    }
    @Test(arguments: ["{}", #"{"modes":7}"#, #"{"modes":[{"kind":"unknown","status":"due"}]}"#, #"{"modes":[{"kind":"morning","status":"unknown"}]}"#, #"{"modes":[{"kind":"morning","status":"inProgress"}]}"#, #"{"modes":[{"kind":"morning","status":"completed"}]}"#, #"{"modes":[{"kind":"morning","status":"blocked"}]}"#])
    func rejectsInvalidMode(_ input: String) { #expect(ReviewDashboardPayload(state: Data(input.utf8)) == nil) }
}
