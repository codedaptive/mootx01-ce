import Foundation
import Testing
@testable import AriaMCP

@Suite("Trusted-user memory operation context")
struct AriaV2MemoryOperationContextTrustedUserTests {
    @Test(arguments: ["first-party:abc", "agent", "", "User", "user"])
    func actingAsTrustedUserPreservesOtherFields(_ callerID: String) {
        let base = AriaV2MemoryOperationContext(
            estateID: UUID(uuid: (0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1)),
            callerID: callerID, serverIdentity: "srv",
            now: { Date(timeIntervalSince1970: 1234567890) }, maximumSensitivity: .restricted,
            exportableOnly: true, recallOrigin: .internal, grantCeiling: .secret,
            grantID: UUID(uuid: (0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 2)))

        let result = base.actingAsTrustedUser(AriaV2TrustedUser())
        #expect(result.callerID == "user")
        #expect(result.trustedUser == AriaV2TrustedUser())
        #expect(result.estateID.uuidString == "00000000-0000-0000-0000-000000000001")
        #expect(result.serverIdentity == "srv")
        #expect(result.now() == Date(timeIntervalSince1970: 1234567890))
        #expect(result.maximumSensitivity == .restricted)
        #expect(result.exportableOnly == true)
        #expect(result.recallOrigin == .internal)
        #expect(result.grantCeiling == .secret)
        #expect(result.grantID?.uuidString == "00000000-0000-0000-0000-000000000002")
    }
}
