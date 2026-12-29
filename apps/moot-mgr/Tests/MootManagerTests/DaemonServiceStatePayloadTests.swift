import Foundation
import Testing
@testable import MootManager

@Suite struct DaemonServiceStatePayloadTests {
    @Test(arguments: [(Int32?(4242), #"{"loaded":true,"running":true,"pid":4242}"#), (nil, #"{"loaded":true,"running":true}"#)])
    func encodesStatus(pid: Int32?, expected: String) throws {
        let payload = DaemonServiceStatePayload(status: DaemonServiceStatus(loaded: true, running: true, pid: pid))
        let actual = try #require(JSONSerialization.jsonObject(with: JSONEncoder().encode(payload)) as? NSDictionary)
        let wanted = try #require(JSONSerialization.jsonObject(with: Data(expected.utf8)) as? NSDictionary)
        #expect(actual == wanted)
    }
}
