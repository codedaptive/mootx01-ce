import Foundation
import Testing
@testable import MootManager

@Suite struct FirstPartyProviderTupleTests {
    @Test func currentTupleIsPinned() throws {
        let object = try #require(JSONSerialization.jsonObject(with: JSONEncoder().encode(FirstPartyProviderTuple.current)) as? [String: String])
        #expect(object == ["contract_version": "1.3.0", "aria_supported_version": "v2", "capability_digest": "071b40ea4ca8c4f2df722d102e41ee643bc6c26a3bcdbb2b0a326a42f17c4e47"])
    }
}
