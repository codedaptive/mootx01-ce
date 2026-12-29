import Foundation
import Testing
@testable import MootManager

@Suite struct ProposalReviewListArgumentsTests {
    @Test func exactShape() throws {
        let object = try #require(JSONSerialization.jsonObject(with: JSONEncoder().encode(ProposalReviewListArguments())) as? NSDictionary)
        #expect(object == ["limit": 500] as NSDictionary)
    }
}
