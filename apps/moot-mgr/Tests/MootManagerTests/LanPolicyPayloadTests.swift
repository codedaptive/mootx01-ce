// Tests LanPolicyPayload(state: Data), a failable initializer over structuredContent.
import Foundation
import Testing
@testable import MootManager

@Suite struct LanPolicyPayloadTests {
    @Test(arguments: [
        (#"{"eligibleCount":2,"ineligibleCount":3,"policyDescription":"Policy","text":"secret"}"#, #"{"eligibleCount":2,"ineligibleCount":3,"policyDescription":"Policy"}"#)
    ])
    func variantEncodesContractShape(input: String, expected: String) throws {
        let value = try #require(LanPolicyPayload(state: Data(input.utf8)))
        let actual = try #require(JSONSerialization.jsonObject(with: JSONEncoder().encode(value)) as? NSDictionary)
        let wanted = try #require(JSONSerialization.jsonObject(with: Data(expected.utf8)) as? NSDictionary)
        #expect(actual == wanted)
    }

    @Test(arguments: [#"{}"#, #"{"eligibleCount":-1,"ineligibleCount":2,"policyDescription":"Policy"}"#, #"{"eligibleCount":1,"ineligibleCount":-2,"policyDescription":"Policy"}"#])
    func undecodableReplyIsNil(_ input: String) {
        #expect(LanPolicyPayload(state: Data(input.utf8)) == nil)
    }
}
