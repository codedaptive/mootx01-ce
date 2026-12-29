// Tests LanActionPayload(action: String, state: Data), a failable initializer over structuredContent.
import Foundation
import Testing
@testable import MootManager

@Suite struct LanActionPayloadTests {
    @Test(arguments: [
        (#"start"#, #"{}"#, #"{"action":"start"}"#),
        (#"stop"#, #"{}"#, #"{"action":"stop"}"#),
        (#"refresh-eligibility"#, #"{}"#, #"{"action":"refresh-eligibility"}"#),
        (#"start"#, #"{"outcome":"started","endpoint":"https://lan.example","authentication":"valid","action":"forged"}"#, #"{"action":"start","outcome":"started","endpoint":"https://lan.example","authentication":"valid"}"#),
        (#"start"#, #"{"outcome":"denied","reason":"lan-policy-forbidden"}"#, #"{"action":"start","outcome":"denied","reason":"lan-policy-forbidden"}"#),
        (#"start"#, #"{"outcome":"failed","reason":"private"}"#, #"{"action":"start","outcome":"failed","reason":"unknown"}"#),
        (#"stop"#, #"{"outcome":"stopped"}"#, #"{"action":"stop","outcome":"stopped"}"#),
        (#"stop"#, #"{"outcome":"failed","reason":"encode-failed"}"#, #"{"action":"stop","outcome":"failed","reason":"unknown"}"#),
        (#"refresh-eligibility"#, #"{"outcome":"updated","eligibleCount":2,"ineligibleCount":3}"#, #"{"action":"refresh-eligibility","outcome":"updated","eligibleCount":2,"ineligibleCount":3}"#),
        (#"refresh-eligibility"#, #"{"outcome":"refused","reason":"lan-policy-forbidden"}"#, #"{"action":"refresh-eligibility","outcome":"refused","reason":"lan-policy-forbidden"}"#),
        (#"refresh-eligibility"#, #"{"outcome":"failed","reason":"unexpected-failure"}"#, #"{"action":"refresh-eligibility","outcome":"failed","reason":"unexpected-failure"}"#)
    ])
    func variantEncodesContractShape(action: String, input: String, expected: String) throws {
        let value = try #require(LanActionPayload(action: action, state: Data(input.utf8)))
        let actual = try #require(JSONSerialization.jsonObject(with: JSONEncoder().encode(value)) as? NSDictionary)
        let wanted = try #require(JSONSerialization.jsonObject(with: Data(expected.utf8)) as? NSDictionary)
        #expect(actual == wanted)
    }

    @Test(arguments: [#"{"outcome":"new"}"#, #"{"outcome":"started","endpoint":7}"#])
    func undecodableReplyIsNil(_ input: String) {
        #expect(LanActionPayload(action: "start", state: Data(input.utf8)) == nil)
    }
}
