import Foundation
import Testing
@testable import MootManager

@Suite struct LaneCommunityCallTests {
    @Test func exactEnvelopeOmitsProvider() throws {
        let call = LaneCommunityCall(name: "moot_community_estate_create", arguments: EstateCreateArguments(name: "Home"))
        let object = try #require(JSONSerialization.jsonObject(with: JSONEncoder().encode(call)) as? NSDictionary)
        #expect(object == ["name": "moot_community_estate_create", "arguments": ["name": "Home"]] as NSDictionary)
    }
}
