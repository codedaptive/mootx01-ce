import Foundation
import GeniusLocusKit
import ServingLib
import Testing
@testable import MootCommunityDaemon

@Suite("RequestedPosture community")
struct RequestedPostureCommunityTests {
    private static let refusals: [(any Error, [String: JSONValue]?)] = [
        (EstateOpenPosture.PostureMismatch.plaintextRequestedOnNonPlaintextFile,
         ["state": .string("blocked"), "reason": .string("posture-mismatch")]),
        (EstateOpenPosture.PostureMismatch.encryptedRequestedOnPlaintextFile,
         ["state": .string("blocked"), "reason": .string("posture-mismatch")]),
        (CommunityDaemonError.unexpectedSchemaVersion(99), nil),
    ]

    @Test("only posture mismatches block without recovery choices", arguments: refusals)
    func postureRefusal(error: any Error, expected: [String: JSONValue]?) {
        #expect(CommunityEstateLifecycleCoordinator.postureRefusal(for: error) == expected)
    }
}
