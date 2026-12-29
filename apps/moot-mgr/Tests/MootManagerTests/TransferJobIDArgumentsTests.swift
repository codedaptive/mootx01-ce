// Tests TransferJobIDArguments(jobID: String) and its Encodable JSON keys.
import Foundation
import Testing
@testable import MootManager

@Suite struct TransferJobIDArgumentsTests {
    @Test func exactEncodedShape() throws {
        let value = TransferJobIDArguments(jobID: "job-J")
        let actual = try #require(JSONSerialization.jsonObject(with: JSONEncoder().encode(value)) as? NSDictionary)
        let expected = try #require(JSONSerialization.jsonObject(with: Data(#"{"jobID":"job-J"}"#.utf8)) as? NSDictionary)
        #expect(actual == expected)
    }
}
