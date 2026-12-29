import Foundation
import Testing
@testable import MootManager

@Suite struct LaneToolCallTests {
    @Test func callHasExactEnvelope() throws {
        let call = LaneToolCall(name: "moot_memory_search", arguments: RecallArguments(query: "hello"))
        let object = try #require(JSONSerialization.jsonObject(with: JSONEncoder().encode(call)) as? NSDictionary)
        let expected: NSDictionary = ["name": "moot_memory_search", "arguments": ["query": "hello"], "first_party_provider": ["contract_version": "1.3.0", "aria_supported_version": "v2", "capability_digest": "071b40ea4ca8c4f2df722d102e41ee643bc6c26a3bcdbb2b0a326a42f17c4e47"]]
        #expect(object == expected)
    }
}
